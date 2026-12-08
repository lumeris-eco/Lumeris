//! Seasonal events: the Halloween Magic Guild Dropout Boy and the Death God contract, and the Nanatsumori Academy
//! ceiling and corridor.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Nanatumori, Wsj};

// ---- Halloween (10023000) --------------------------------------------------------------------------------------

const DROPOUT_BOY: &str = "Magic Guild Dropout Boy";
const MAGIC_BROOMS: [u32; 5] = [60072100, 60072101, 60072102, 60072103, 60072104];
const MAGIC_BROOM_DX: u32 = 60072101;

/// Magic Guild Dropout Boy (13000000), Halloween event (map 10023000): the broom quest, its Magic Broom DX reward and
/// the flight to the Northern Magic School.
pub const MAGIC_GUILD_DROPOUT_BOY: EventDef = event_def(
    13000000,
    "Script.M10023000.S13000000",
    EventKind::Npc,
    magic_guild_dropout_boy,
);

fn magic_guild_dropout_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (school, got_broom, broom, name) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Wsj::GotBroomDx),
                pc.c_mask.test_flag(Wsj::GotBroom),
                pc.inventory
                    .equipment(EquipSlot::RightHand)
                    .is_some_and(|i| MAGIC_BROOMS.contains(&i.id)),
                pc.name.clone(),
            )
        })?;
        if school {
            if broom {
                ctx.say_t(161, "Whoa, hey, it's flying!!$R;Huh, why is it flying???$R;$R(Uh oh!$R;  Did the magic fail?$R;$R  If the Master finds out……)$R;$P……Well, whatever.$R;$RHm, ah, no no, it's nothing.$R;Don't worry about it.$R;$RThat's right, since we're here,$R;want to come to our school?$R;$PA hall of learning where wizards$R;who can only travel by magic broom$R;gather together.$R;$RTo the Northern Magic School,$R;affiliated with the Magic Guild Main Temple!$R;$PBesides, today happens to be$R;the Samhain festival day.$R;", DROPOUT_BOY)?;
                match ctx
                    .select("What to do?", "", &["Don't go", "Go", "What's Samhain?"])
                    .await?
                {
                    1 => return Ok(()),
                    2 => {
                        ctx.say_t(131, "That's the spirit!$R;$PWell then, let's fly!$R;$RClose your eyes, listen to the voice of the wind$R;and your body gradually becomes lighter…$R;$RLighter…$R;", DROPOUT_BOY)?;
                        ctx.show_effect(8066)?;
                        ctx.wait(3960)?;
                        ctx.warp(10069001, 141, 208)?;
                        ctx.show_effect_on(10824, 4539)?;
                        ctx.show_effect_on(11626, 4539)?;
                        ctx.show_effect_on(10215, 4539)?;
                        return Ok(());
                    }
                    3 => {
                        ctx.say_t(131, "I see, normally you wouldn't know.$R;$RThe Samhain festival is$R;one of the witch celebrations$R;for summoning spirits of the dead.$R;$PToday happens to be$R;the day between one year and the next.$R;$ROriginally, the two incompatible$R;worlds of the living and the dead$R;can mix on this special day.$R;$PFrom the gates of the dead watched over by Cerberus,$R;we summon spirits of the dead, snow spirits,$R;the Ice Queen, and Death Gods,$R;to grant peaceful death to the land…$R;$PIt's a bit different from the Halloween$R;they do in this town.$R;$RIt's much, much more$R;of a serious wizard's ritual.$R;", DROPOUT_BOY)?;
                        return Ok(());
                    }
                    _ => {}
                }
            }
            return ctx.say_t(131, "Cleaning really has to be$R;done by yourself, after all.$R;$P…But it's such a hassle, so$R;I tried using magic to make this broom do it,$R;but…$Rit's not working out.$R;", DROPOUT_BOY);
        }

        if got_broom {
            ctx.say_t(131, &format!("Phew, somehow$R;inviting you to tea seems like a lie.$R;$PThis is the auto-cleaning \"Magic Broom\"$R;I made to skip cleaning duty.$R;$PSince I don't need it after all,$R;{name}, you take it.$R;$RI'll clean by myself!$R;"), DROPOUT_BOY)?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc_t(0, 131, "Got the \"Magic Broom DX\"!$R;", " ")?;
            // gift: one-time broom reward; GotBroomDx is set in the same step and routes every later talk above
            ctx.give_item(MAGIC_BROOM_DX, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::GotBroomDx, true))?;
            return ctx.say_t(131, &format!("{name},$R;I really owe you one$R;$RI'm really, really thankful!$R;$PWell then, see you again!$R;Let's both do our best!$R;"), DROPOUT_BOY);
        }

        ctx.say_t(112, "I skipped cleaning duty!$R;Ah, this might be bad.$R;Will I get scolded?$R;$RBut I can't go back now!$R;", DROPOUT_BOY)?;
        if ctx
            .select(
                "What to do?",
                "",
                &["Call out to him", "I have no business with sulking bugs!"],
            )
            .await?
            == 1
        {
            ctx.say_t(131, "What, you?$R;$RI'm the world's greatest wizard! (planned)$R;Don't talk to me so casually!$R;", DROPOUT_BOY)?;
            let opts = [
                "I'm the world's greatest adventurer! (planned)",
                "I'm the world's greatest adventurer! (planned)",
                "I don't deal with kids",
            ];
            if ctx.select("Talk back!", "", &opts).await? == 3 {
                return Ok(());
            }
            ctx.say_t(131, &format!("……$R;$P……Hehehe!$R;$RYou know, you're kinda interesting!$R;Let's be friends!$R;$PMy name is Henpiko.$R;I'm a wizard training at the$R;Magic Guild Main Temple in Northern City.$R;$RWhat's your name?$R;$P……Hmm hmm.$R;So you're called {name}.$R;Nice to meet you!$R;$POh right, let's get tea somewhere.$R;I know a delicious place……$R;$RBut it's a bit far.$R;$PAh, don't worry.$R;I'll teleport you with my magic!$R;$RHere we go!$R;"), DROPOUT_BOY)?;
            ctx.show_effect(8066)?;
            ctx.wait(990)?;
            ctx.warp(50000000, 3, 3)?;
        }
        Ok(())
    })
}

// ---- Halloween (10024000) --------------------------------------------------------------------------------------

const DEATH_GOD: &str = "Death God";
const VOICE: &str = "Mysterious Voice";
const VOICE_GONE: &str = "(…The voice can no longer be heard.)$R;";
const NO_GOLD: &str = "…You don't have enough gold…$R;";
const BAGS_FULL: &str = "…Your bags are full…$R;Make some space and come back…$R;";

/// Mysterious Man (13000214), Halloween event (map 10024000): the Death God contract, paying gold for the Death God
/// outfit.
pub const MYSTERIOUS_MAN: EventDef = event_def(
    13000214,
    "Script.M10024000.S13000214",
    EventKind::Npc,
    mysterious_man,
);

fn mysterious_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::ContractMade))? {
            if ctx.random(0, 99)? < 30 {
                ctx.say_t(0, "(…A voice can be heard from somewhere.)$R;", "")?;
                ctx.say_t(0, "…Guhya……$R;", VOICE)?;
                ctx.say_t(0, "……$R;", VOICE)?;
                ctx.say_t(0, VOICE_GONE, "")?;
            }
            return contract(ctx).await;
        }
        ctx.say_t(0, "(…A voice can be heard from somewhere.)$R;", VOICE)?;
        ctx.say_t(0, "……Happy~Hallowee~n…$R;", VOICE)?;
        if ctx
            .select(
                "Who could it be?",
                "",
                &["Search for the source of the voice", "Ignore it"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(0, "…Guhyahya.$R;$P……Are you searching for me…?$R;$R…It's useless to do that, you know?$R;$P…If you wish to behold my form……$R;there's no way other than$R;abandoning that body of yours…$R;$P…Guhya, guhya.$R;", VOICE)?;
        if ctx
            .select(
                "What to do?",
                "",
                &["Who's there!", "State your name", "Your laugh is creepy"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(
            0,
            "……Hmm, me?$R;$RGuhyahyahya…$R;Very well, I shall tell you……$R;",
            VOICE,
        )?;
        ctx.say_t(0, "Listen well!$R;$R…I am the being known in your world$R;as the \"Death God\".$R;$PI'd like to give you a more detailed explanation,$R;but explaining to one who's about to die$R;would be useless…$R;$RGuhyahyahya!$R;", DEATH_GOD)?;
        if ctx
            .select(
                "What to do?",
                "",
                &["Have him explain the reason", "Ignore him"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(0, "Very well…I'll tell you…$R;$P…The candy you ate just now…$R;$RA certain curse was placed on it…$R;When you ate it…$R;the contract \"I offer my soul to the Death God\"$R;was made…$R;$PWell, it's a kind of curse…$R;", DEATH_GOD)?;
        ctx.say_t(0, "…Now, it's about time…$R;$R…Anything you'd like to leave as last words?$R;$PThough,$R;$Reven if you leave words for me, the Death God,$R;……nothing will remain anyway!$R;", DEATH_GOD)?;
        if ctx
            .select("Last words?", "", &["Please save me", "Please let me go"])
            .await?
            != 1
        {
            return Ok(());
        }
        ctx.say_t(0, "…Are those your only last words?$R;$R…A contract is a contract…$R;Resign yourself! Close your eyes!$R;I shall take that soul!!$R;", DEATH_GOD)?;
        ctx.wait(1650)?;
        ctx.say_t(0, "……$R;", DEATH_GOD)?;
        ctx.say_t(0, "……Guhyahya!$R;$RScared, weren't you!?$R;$PSoul-hunting in this world is forbidden!$R;Unfortunately, I cannot take your soul.$R;$PMoreover, during this Halloween season,$R;my job isn't soul-hunting,$R;but to entertain you brats…$R;", DEATH_GOD)?;
        ctx.say_t(0, "…Now then, business time!$R;$PHalloween limited event!$R;$RWould you like to start a contract with the Death God?$R;", DEATH_GOD)?;
        if ctx.select("Make a deal?", "", &["Yes", "Decline"]).await? != 1 {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::ContractMade, true))?;
        contract(ctx).await
    })
}

/// Takes `amount` gold with the purchase sound before it; false (and the "not enough gold" line) when the PC has
/// less. The gold is read and taken in the same step as the select reply it follows.
fn pay(ctx: &mut ScriptCtx, amount: i64) -> Result<bool, ScriptError> {
    if ctx.pc_mut(|pc| pc.gold())? < amount {
        ctx.say_t(0, NO_GOLD, DEATH_GOD)?;
        return Ok(false);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - amount))?;
    Ok(true)
}

/// The contract: four payments, then a last payment of 100000 gold confirmed three times, then the reward.
async fn contract(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(0, "…Guhehe, contract concluded…$R;$PThe deal is simple,$R;you just need to answer yes or no$R;to what I demand.$R;$PNow then, let's begin…$R;", DEATH_GOD)?;

    const STEPS: [(&str, &str, &str, &str, i64); 4] = [
        (
            "Give me 100 gold.$R;",
            "Pay 100G?",
            "Pay (100 gold)",
            "Paid 100 gold.$R;",
            100,
        ),
        (
            "Next is 500 gold…$R;",
            "Pay 500G?",
            "Pay (500 gold)",
            "Paid 500 gold.$R;",
            500,
        ),
        (
            "Next is 1000 gold…$R;",
            "Pay 1000G?",
            "Pay (1000 gold)",
            "Paid 1000 gold.$R;",
            1000,
        ),
        (
            "Next is 10000 gold…$R;",
            "Pay 10000G?",
            "Pay (10000 gold)",
            "Paid 10000 gold.$R;",
            10000,
        ),
    ];
    for (ask, title, yes, paid, amount) in STEPS {
        ctx.say_t(0, ask, DEATH_GOD)?;
        if ctx.select(title, "", &["Don't pay", yes]).await? != 2 {
            return refuse(ctx).await;
        }
        if !pay(ctx, amount)? {
            return Ok(());
        }
        ctx.say_t(0, paid, "")?;
    }

    ctx.say_t(0, "…Guhyahyahya!$R;$RYou actually paid up!!$R;…You're rich, aren't you…$R;$P…The next is the last…$R;$PGuhehe…100000 gold…$R;", DEATH_GOD)?;
    if ctx
        .select("Pay 100000G?", "", &["Don't pay", "Pay (100000 gold)"])
        .await?
        != 2
    {
        return refuse(ctx).await;
    }
    ctx.say_t(
        0,
        "Guhya!?$R;$PAre you really sure…?$R;Don't blame me if you regret it……?$R;",
        DEATH_GOD,
    )?;
    if ctx
        .select(
            "Really pay 100000G?",
            "",
            &["Don't pay", "Pay! (100000 gold)"],
        )
        .await?
        != 2
    {
        return refuse(ctx).await;
    }
    ctx.say_t(
        0,
        "…Are you really sure…?$R;Don't complain later, okay…?$R;",
        DEATH_GOD,
    )?;
    if ctx
        .select("Pay 100000G?", "", &["Don't pay!!", "Pay!! (100000 gold)"])
        .await?
        != 2
    {
        return refuse(ctx).await;
    }
    // security: checks bag space before the 100000 gold is taken, so a full bag cannot eat the gold
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(0, BAGS_FULL, DEATH_GOD);
    }
    if !pay(ctx, 100000)? {
        return Ok(());
    }
    ctx.say_t(0, "Guhya-hyahya!$R;Contract sealed!$R;$PGuhyahya!$R;$RFeels good…!$R;I'll give you my treasured item!$R;", "")?;
    ctx.say_t(0, "…Guhehe…$R;……Take good care of it…$R;", DEATH_GOD)?;
    ctx.say_t(0, VOICE_GONE, DEATH_GOD)?;
    give_reward(ctx)
}

/// The paid reward: Death God's Cloak, Robe and Scythe in turn, then a Halloween Hat or Mask (50 % each). Runs in
/// the same step as the 100000 gold payment and its bag-space check.
fn give_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let (given, given2, given3) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (
            m.test_flag(Wsj::ItemGiven1),
            m.test_flag(Wsj::ItemGiven2),
            m.test_flag(Wsj::ItemGiven3),
        )
    })?;
    if given3 {
        if ctx.random(0, 99)? < 50 {
            // gift: paid for with the 100000 gold taken in this step
            return ctx.give_item(10048552, 1, 0, 0); // Halloween Hat
        }
        // gift: paid for with the 100000 gold taken in this step
        return ctx.give_item(10048200, 1, 0, 0); // Halloween Mask
    }
    if given2 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::ItemGiven3, true))?;
        // gift: paid for with the 100000 gold taken in this step
        return ctx.give_item(60104660, 1, 0, 0); // Death God's Scythe
    }
    if given {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::ItemGiven2, true))?;
        // gift: paid for with the 100000 gold taken in this step
        return ctx.give_item(50051750, 1, 0, 0); // Death God's Robe
    }
    // gift: paid for with the 100000 gold taken in this step
    ctx.give_item(50039650, 1, 0, 0)?; // Death God's Cloak
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::ItemGiven1, true))
}

/// Declining a payment: the Death God asks for two fruits and hands out a consolation candy.
async fn refuse(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(0, "…Guhya?$R;…A bit too expensive…?$R;", DEATH_GOD)?;
    ctx.say_t(
        0,
        "…Mmm…well then……$R;…A red, round…$R;fruit, give me one…$R;",
        DEATH_GOD,
    )?;
    if ctx
        .select("Hand it over?", "", &["Hand it over", "Don't hand it over"])
        .await?
        != 1
    {
        return Ok(());
    }
    ctx.say_t(0, "……$R;$R…Oh! That's it, that's it!$R;", DEATH_GOD)?;
    ctx.say_t(0, "Next is…$R;", DEATH_GOD)?;
    ctx.say_t(
        0,
        "…An orange-colored, sweet and sour$R;fruit, give me one…$R;",
        DEATH_GOD,
    )?;
    if ctx
        .select("Hand it over?", "", &["Hand it over", "Don't hand it over"])
        .await?
        != 1
    {
        return Ok(());
    }
    ctx.say_t(
        0,
        "……$R;$R…Where's the orange-colored sweet and sour one?$R;…A pity…a pity……$R;",
        DEATH_GOD,
    )?;
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(0, BAGS_FULL, DEATH_GOD);
    }
    // security: gives the candy only while the PC holds none, so declining again cannot farm it
    if ctx.count_item(10002800)? < 1 {
        // gift: one consolation candy, held at most once at a time
        ctx.give_item(10002800, 1, 0, 0)?;
    }
    ctx.say_t(0, VOICE_GONE, "")
}

// ---- Nanatsumori Academy: Above the Ceiling (20032002) ---------------------------------------------------------

/// Ceiling exit (10001713), Nanatsumori Academy Above the Ceiling (map 20032002): warps to the corridor.
pub const CEILING_EXIT: EventDef = event_def(
    10001713,
    "Script.M20032002.S10001713",
    EventKind::Npc,
    ceiling_exit,
);

fn ceiling_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(20129001, 8, 1) })
}

/// Collapsed spot (18000218), Nanatsumori Academy Above the Ceiling (map 20032002): after the task, warps deeper beneath the ceiling.
pub const COLLAPSED_SPOT: EventDef = event_def(
    18000218,
    "Script.M20032002.S18000218",
    EventKind::Npc,
    collapsed_spot,
);

fn collapsed_spot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Nanatumori::TaskCompleted))? {
            ctx.say_npc_t(0, 0, "There's a place that$R;looks collapsed……$R;$PIt seems I can$R;proceed deeper from here……$R;", "")?;
            ctx.play_sound(2518, false, 100, 50)?;
            ctx.say_npc_t(
                0,
                0,
                "If I move the stones,$R;I should be able to$R;get inside somehow.$R;",
                "",
            )?;
            ctx.warp(50065000, 5, 8)?;
        }
        Ok(())
    })
}

// ---- Nanatsumori Academy: Corridor (20129001) ------------------------------------------------------------------

const DEAD_END: &str = "$PHowever,$R;strangely,$R;this hallway doesn't$R;lead anywhere.$R;$PIt seems to be$R;a dead end……$R;";
const TURN_AROUND: [&str; 6] = ["Turn around"; 6];

/// Bulletin board (18000213), Nanatsumori Academy Corridor (map 20129001): the photo and the rift on the board.
pub const BULLETIN_BOARD: EventDef = event_def(
    18000213,
    "Script.M20129001.S18000213",
    EventKind::Npc,
    bulletin_board,
);

fn bulletin_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (second, aquarium2, first) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Nanatumori::Corridor2),
                m.test_flag(Nanatumori::Aquarium2),
                m.test_flag(Nanatumori::Corridor1),
            )
        })?;
        let say = |ctx: &mut ScriptCtx, m: &str| ctx.say_npc_t(0, 0, m, "");
        if second {
            return say(
                ctx,
                "It looks like just a hallway.$R;What was that$R;earlier……?$R;",
            );
        }
        if aquarium2 {
            say(ctx, &format!("It looks like just a hallway$R;{DEAD_END}"))?;
            ctx.play_sound(2554, false, 100, 50)?;
            say(
                ctx,
                "On the hallway bulletin$R;board, I noticed$R;something unfamiliar.$R;$PWhat could this be……?$R;$PLooking closely, I can$R;see something like a$R;tear or rift.$R;",
            )?;
            ctx.select("What to do?", "", &["Investigate"]).await?;
            say(ctx, "I slowly$R;reached out my hand.$R;")?;
            ctx.play_sound(2123, false, 100, 50)?;
            say(
                ctx,
                "Suddenly my hand was grabbed!$R;$PAnd it's being pulled in$R;with tremendous force!$R;$PFrom inside the hole,$R;I sense many presences.$R;$PThey appear to be wearing$R;uniforms.$R;$PAre they students of$R;this school?$R;$PAnd they all have$R;expressionless faces,$R;just staring at me.$R;",
            )?;
            ctx.play_sound(2123, false, 100, 50)?;
            say(
                ctx,
                "I forcefully pulled my$R;hand out.$R;$P……$R;$P………$R;$PA cold sweat is$R;breaking out……$R;",
            )?;
            say(
                ctx,
                "The tear-like thing on$R;the bulletin board was$R;already gone.$R;$PWhat was that……?$R;",
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Nanatumori::Corridor2, true));
        }
        if first {
            return say(ctx, &format!("It looks like just a hallway$R;{DEAD_END}"));
        }
        say(ctx, &format!("It looks like just a hallway.$R;{DEAD_END}"))?;
        say(ctx, "I examined the wall……$R;")?;
        say(
            ctx,
            "Other than being a$R;dead end, there's nothing$R;particularly unusual.$R;The wallpaper has peeled,$R;exposing the bare stone……$R;And there are no windows.$R;",
        )?;
        ctx.play_sound(2554, false, 100, 50)?;
        say(
            ctx,
            "Looking closely,$R;there's something like$R;a bulletin board left$R;on part of the wall.$R;",
        )?;
        if ctx
            .select("What to do?", "", &["Leave it", "Examine closely"])
            .await?
            == 2
        {
            say(
                ctx,
                "On the bulletin board,$R;various student photos,$R;diaries, event notices$R;and the like$R;are posted……$R;$PA large photo posted$R;in the center stands out.$R;",
            )?;
            say(
                ctx,
                "Something feels off……$R;$PWhat's strange about it?$R;$PThis photo seems to be a$R;graduation photo or a$R;commemorative shot of$R;students gathered in the$R;courtyard.$R;$PIn the upper left, perhaps$R;for absent students,$R;two round-bordered photos$R;  of students are pasted on.$R;$P……$R;",
            )?;
            say(
                ctx,
                "I figured out what's$R;off……$R;$PIt's shot from a slightly$R;elevated position so all$R;the students fit in.$R;$PThe background is the$R;school……$R;Probably Nanatsumori Academy$R;$PSo, the person who took$R;this photo……$R;",
            )?;
            ctx.play_sound(2236, false, 100, 50)?;
            say(
                ctx,
                "From where were they shooting?$R;$PAnd……$R;Maybe it's just my$R;imagination, but the$R;students seem to be facing$R;the photos of the absent$R;students rather than$R;the camera.$R;$PThere doesn't seem to be$R;anything else of note.$R;",
            )?;
            say(ctx, "Let's go look$R;elsewhere……$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Nanatumori::Corridor1, true))?;
        }
        Ok(())
    })
}

/// Crumbled stairs (18000214), Nanatsumori Academy Corridor (map 20129001): the white figure, the passage to the
/// attic and, during the task, the climb up.
pub const CRUMBLED_STAIRS: EventDef = event_def(
    18000214,
    "Script.M20129001.S18000214",
    EventKind::Npc,
    crumbled_stairs,
);

fn crumbled_stairs(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (task, appeared, third) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Nanatumori::TaskAccepted),
                m.test_flag(Nanatumori::GhostAppeared),
                m.test_flag(Nanatumori::Corridor3),
            )
        })?;
        let say = |ctx: &mut ScriptCtx, m: &str| ctx.say_npc_t(0, 0, m, "");
        if task {
            say(ctx, "I can see crumbled stairs$R;in the back.$R;")?;
            if ctx.select("What to do?", "", &["Climb", "Don't"]).await? == 1 {
                say(ctx, "I stepped onto the$R;crumbled stairs……$R;")?;
                return ctx.warp(20032002, 110, 114);
            }
        }
        if appeared {
            return say(
                ctx,
                "I can see crumbled stairs$R;in the back.$R;$P……$R;$PFor now, let me$R;not enter.$R;",
            );
        }
        if third {
            ctx.play_sound(2554, false, 100, 50)?;
            say(ctx, "!?$R;")?;
            ctx.play_sound(2236, false, 100, 50)?;
            say(ctx, "Just now……$R;I felt something pass behind me.$R;")?;
            ctx.select("Turn around?", "", &["Yes"; 6]).await?;
            say(
                ctx,
                "I decided to turn around……$R;$PSlowly,$R;I turn around……$R;$PMaybe it's my imagination,$R;but my feet feel numb$R;and won't move……$R;$POn the back of my neck,$R;I feel something like a$R;warm breeze.$R;$PI can clearly tell$R;something is behind me.$R;$PWhat will be there$R;when I turn around?$R;$PMaybe I should$R;stop……$R;",
            )?;
            ctx.select("What to do?", "", &TURN_AROUND).await?;
            ctx.play_sound(2236, false, 100, 50)?;
            say(
                ctx,
                "There was nothing there.$R;But……$R;$PI clearly saw it.$R;$PSomething white$R;disappearing into the wall$R;behind me……$R;$P……What was$R;that?$R;$PThere's something in$R;this school.$R;There's no doubt about it.$R;$PBut,$R;what is it?$R;$P……Let's investigate$R;where the white thing$R;disappeared……$R;",
            )?;
            ctx.play_sound(2554, false, 100, 50)?;
            say(ctx, "!!$R;")?;
            say(
                ctx,
                "There's a place where$R;the gap between the wall$R;stones is strangely large……$R;$PWhat could this be?$R;",
            )?;
            say(
                ctx,
                "I reach my hand inside……$R;$PIt seems to be filled$R;with cool air.$R;$PThe space inside is$R;wider than expected.$R;$PIt feels like I could$R;barely squeeze inside……$R;",
            )?;
            if ctx
                .select("What to do?", "", &["Try going inside", "Don't"])
                .await?
                == 1
            {
                ctx.play_sound(2444, false, 100, 50)?;
                say(
                    ctx,
                    "I decided to try going$R;inside……$R;$PIt's narrow, but I can$R;barely get through.$R;Inside is wrapped in darkness,$R;but I can't say I can't$R;see anything at all.$R;$PIs light coming in$R;from somewhere……?$R;",
                )?;
                ctx.play_sound(2410, false, 100, 50)?;
                say(
                    ctx,
                    "I move slowly inside……$R;$PIf I can find where$R;that white thing$R;disappeared to,$R;I might learn something.$R;$PI advance bit by bit$R;through the narrow darkness……$R;",
                )?;
                ctx.play_sound(2410, false, 100, 50)?;
                say(
                    ctx,
                    "Suddenly, I saw a$R;faint light ahead.$R;$PSo there really is$R;something there……$R;",
                )?;
                ctx.play_sound(2446, false, 100, 50)?;
                say(ctx, "?$R;")?;
                ctx.play_sound(2236, false, 100, 50)?;
                say(
                    ctx,
                    "……$R;I feel like something$R;is behind me.$R;$P……Right now that$R;doesn't matter.$R;$PFirst let's confirm$R;the source of that light.$R;",
                )?;
                ctx.play_sound(2410, false, 100, 50)?;
                say(
                    ctx,
                    "I move forward slowly……$R;$PGradually, gradually$R;I feel like I'm going$R;upward.$R;$PRather than just open space,$R;this seems to be a passage.$R;",
                )?;
                ctx.play_sound(2410, false, 100, 50)?;
                ctx.wait(2970)?;
                ctx.play_sound(2411, false, 100, 50)?;
                say(
                    ctx,
                    "I hear footsteps behind me.$R;$PIt must be my imagination……$R;$PProbably my own footsteps$R;echoing.$R;",
                )?;
                ctx.play_sound(2410, false, 100, 50)?;
                ctx.wait(1980)?;
                ctx.play_sound(2411, false, 100, 20)?;
                say(
                    ctx,
                    "The light is getting closer……$R;$PIt seems there's actually$R;a place where light is$R;leaking through……$R;$PI emerged into a wide space.$R;$PSpacious enough to$R;stand and walk……$R;$PThere appear to be many supports.$R;Is this an attic-like$R;space?$R;",
                )?;
                ctx.play_sound(2446, false, 100, 20)?;
                say(
                    ctx,
                    "……At that moment,$R;I felt an eerie presence$R;right nearby.$R;$PI can at least tell$R;something is there.$R;$PIn a corner of the room,$R;there is something with$R;an abnormally strong presence.$R;",
                )?;
                ctx.play_sound(2446, false, 100, 20)?;
                say(
                    ctx,
                    "That oppressive presence$R;seems to have noticed me.$R;$PIt's slowly approaching……$R;$PHeading straight$R;toward me……$R;",
                )?;
                ctx.play_sound(2411, false, 100, 50)?;
                say(
                    ctx,
                    "That presence is$R;hot, heavy, and$R;covered with countless curses……$R;$PI want to flee, but$R;my feet won't move.$R;$PThe presence draws$R;closer and closer.$R;",
                )?;
                ctx.play_sound(2451, false, 100, 50)?;
                say(ctx, "Something cold touched my neck.$R;")?;
                say(
                    ctx,
                    "It feels damp and wet,$R;and clearly has the shape$R;of a hand.$R;$PWho is it……?$R;$PHowever……$R;$PThat hand was clearly$R;freezing cold.$R;$PCompletely lacking warmth.$R;",
                )?;
                ctx.select("What to do?", "", &TURN_AROUND).await?;
                ctx.play_sound(2234, false, 100, 50)?;
                ctx.wait(2970)?;
                ctx.select("!", "", &["!!!"]).await?;
                say(
                    ctx,
                    "……$R;$PThat was……$R;$PWhat was that……?$R;$PWhen I came to,$R;I was back in the hallway……$R;",
                )?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Nanatumori::GhostAppeared, true))?;
            }
            return Ok(());
        }
        say(
            ctx,
            "Something feels off……$R;$PBut, it doesn't seem$R;relevant right now.$R;",
        )
    })
}

/// Buried stairs (18000215), Nanatsumori Academy Corridor (map 20129001): a dead end.
pub const BURIED_STAIRS: EventDef = event_def(
    18000215,
    "Script.M20129001.S18000215",
    EventKind::Npc,
    buried_stairs,
);

fn buried_stairs(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "There are crumbled stairs……$R;$PThey've been completely$R;buried, so it seems$R;I can't proceed.$R;", "")
    })
}

/// Exit (10001707), Nanatsumori Academy Corridor (map 20129001): warps to the mansion entrance.
pub const CORRIDOR_EXIT: EventDef = event_def(
    10001707,
    "Script.M20129001.S10001707",
    EventKind::Npc,
    corridor_exit,
);

fn corridor_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(30091007, 8, 3) })
}

pub static EVENTS: &[EventDef] = &[
    MAGIC_GUILD_DROPOUT_BOY,
    MYSTERIOUS_MAN,
    CEILING_EXIT,
    COLLAPSED_SPOT,
    BULLETIN_BOARD,
    CRUMBLED_STAIRS,
    BURIED_STAIRS,
    CORRIDOR_EXIT,
];
