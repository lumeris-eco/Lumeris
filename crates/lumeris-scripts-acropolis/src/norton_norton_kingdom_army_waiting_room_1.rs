//! Norton: the monk sisters and the medal item box in the Northern Kingdom Army Garrison, the Northern Magic Shop
//! clerk with the Northern Elixir errand, Queen Verdigarde's projection in the audience chamber, and the Queen's Key
//! treasure chests in the palace treasury.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{NDFlags, Wsj};

const QUEENS_KEY: u32 = 10022600;
const RESURRECTION_POTION: u32 = 10000604;
const NORTHERN_ELIXIR: u32 = 10000109;
const SILVER_MEDAL: u32 = 10009600;
const YOUNG_FEMALE_MONK: u32 = 11000254;
const FEMALE_MONK: u32 = 11000255;
const COME_AGAIN: &str = "Well... come back again!$R;";
const ELIXIR_GIVEN: &str = "Here, take it......$R;";
const ELIXIR_OBTAINED: &str = "Obtained 'Northern Elixir'$R;";
const ELIXIR_BAG_FULL: &str = "I want to give you the medicine$R;but lighten your load first$R;";

// ---- Northern Kingdom Army Garrison (30162001) -------------------------------------------------------------------

/// Female Monk (11000255), Northern Kingdom Army Garrison (map 30162001): scolds her little sister.
pub const FEMALE_MONK_255: EventDef = event_def(
    FEMALE_MONK,
    "Script.M30162001.S11000255",
    EventKind::Npc,
    female_monk_255,
);

fn female_monk_255(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "You$R;tripped in front of Her Majesty$R;the other day, didn't you?$R;$RWhat were you thinking?$R;How can you be so careless$R;")?;
        ctx.say_npc(YOUNG_FEMALE_MONK, 131, "I'm sorry, sister$R;(sobbing)$R;")
    })
}

/// Female Monk (11000256), Northern Kingdom Army Garrison (map 30162001): talks about the national flower.
pub const FEMALE_MONK_256: EventDef = event_def(
    11000256,
    "Script.M30162001.S11000256",
    EventKind::Npc,
    female_monk_256,
);

fn female_monk_256(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "The rose is the national flower of the Norton Kingdom$R;Don't you think it's beautiful...$R;")
    })
}

/// Item Box (12001087), Northern Kingdom Army Garrison (map 30162001): one silver medal for a treasure draw.
pub const ITEM_BOX: EventDef = event_def(
    12001087,
    "Script.M30162001.S12001087",
    EventKind::Npc,
    item_box,
);

fn item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc(
            0,
            131,
            "What amazing item could it be?$R;An item box that gets your hopes up!$R;",
        )?;
        if ctx
            .select(
                "Which medal to use?",
                "",
                &["1 Silver Medal", "Not interested"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        if ctx.count_item(SILVER_MEDAL)? < 1 {
            return ctx.say_npc(0, 131, "No silver medal$R;");
        }
        ctx.play_sound(2060, false, 100, 50)?;
        let group = match ctx
            .select(
                "What kind of handle?",
                "",
                &["'Cute'", "'Cool'", "'Practical'"],
            )
            .await?
        {
            1 => "SILVER_B1",
            2 => "SILVER_B2",
            3 => "SILVER_B3",
            _ => return Ok(()),
        };
        ctx.play_sound(2429, false, 100, 50)?;
        ctx.wait(1000)?;
        // security: the medal is taken before the draw, so a medal dropped during the select buys nothing
        ctx.take_item(SILVER_MEDAL, 1)?;
        ctx.give_random_treasure(group)?;
        ctx.say_npc(0, 131, "Got the item!$R;")
    })
}

/// Young Female Monk (11000254), Northern Kingdom Army Garrison (map 30162001): plans a holiday with her sister.
pub const YOUNG_FEMALE_MONK_254: EventDef = event_def(
    YOUNG_FEMALE_MONK,
    "Script.M30162001.S11000254",
    EventKind::Npc,
    young_female_monk,
);

fn young_female_monk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Sister, on this next holiday$R;let's go shopping together$R;",
        )?;
        ctx.say_npc(FEMALE_MONK, 131, "Sure$R;Where to?$R;")?;
        ctx.say_npc(
            YOUNG_FEMALE_MONK,
            131,
            "Where do you want to go, sister?$R;",
        )?;
        ctx.say_npc(
            FEMALE_MONK,
            131,
            "Me?$R;$RAnywhere is fine$R;As long as I'm with you...$R;",
        )
    })
}

// ---- Northern Magic Shop (30001001) ------------------------------------------------------------------------------

/// Magic Shop Clerk (11000222), Northern Magic Shop (map 30001001): shop 74, the Halloween boundary stone hint and
/// the Northern Elixir errand of quest 12010017.
pub const MAGIC_SHOP_CLERK: EventDef = event_def(
    11000222,
    "Script.M30001001.S11000222",
    EventKind::Npc,
    magic_shop_clerk,
);

fn magic_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::BoundaryStone))? {
            ctx.say_t(131, "Barrier-Breaking Stone?$R;$RYou're looking for something rare......$R;$PThat's a precious item$R;managed by the army.$R;$RIt's not something ordinary people$R;like us can easily get.$R;$PHehehe......$R;Don't make such a sad face.$R;$RJust ask someone from the army.$R;$PThose folks have a soft spot for the opposite sex.$R;$RGive them a present and$R;they'll do whatever you ask.$R;$PSomeone who knows this town well$R;would probably know$R;what they like, don't you think?$R;", "Magic Shop Clerk")?;
            return ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Wsj::TalkedToShopClerk, true);
                pc.c_mask.set_flag(Wsj::BoundaryStone, false);
            });
        }
        if ctx.pc_mut(|pc| pc.quest.as_ref().is_some_and(|q| q.id == 12010017))? {
            return mothers_medicine(ctx).await;
        }
        match ctx
            .select("...Welcome", "", &["Buy", "Sell", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(74).await?,
            2 => ctx.open_shop_sell(74).await?,
            _ => {}
        }
        ctx.say(131, COME_AGAIN)
    })
}

/// The Northern Elixir: hands over an elixir already made, or makes one from one petal of each of the 6 elements.
async fn mothers_medicine(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(NORTHERN_ELIXIR)? >= 1 {
        return ctx.say(131, "Take the medicine and rest$R;She'll get better$R;");
    }
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::NortonElixir))? {
        if ctx.check_inventory(NORTHERN_ELIXIR, 1)? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::NortonElixir, false))?;
            // gift: the elixir paid for with the petals, owed while NortonElixir is set and cleared right before
            ctx.give_item(NORTHERN_ELIXIR, 1, 0, 0)?;
            ctx.say(131, ELIXIR_GIVEN)?;
            return ctx.say_npc(0, 131, ELIXIR_OBTAINED);
        }
        return ctx.say(131, ELIXIR_BAG_FULL);
    }
    ctx.say(131, "'Northern Elixir'?$R;What you're looking for is precious...$R;$PThat's a magical medicine that's been$R;passed down in Norton since ancient times$R;$RI'm sorry,$R;this shop doesn't carry it$R;$PWell... don't be discouraged$R;$RI know how to make it$R;If you bring me the materials, I'll make one$R;")?;
    match ctx
        .select("Make Northern Elixir?", "", &["Make", "Don't make"])
        .await?
    {
        1 => {
            const PETALS: [u32; 6] = [10043201, 10043203, 10043204, 10043207, 10043208, 10043209];
            for id in PETALS {
                if ctx.count_item(id)? < 1 {
                    return ctx.say(131, "The materials need petals$R;of all 6 elements, one each$R;$RThe elemental flowers$R;grow all over the Acronia continent$R;Go find them$R;");
                }
            }
            // security: the petals are taken before the flag that owes the elixir is set
            for id in PETALS {
                ctx.take_item(id, 1)?;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::NortonElixir, true))?;
            ctx.say(131, "Leave the rest to me$R;$PSigh... I'm a bit tired$R;$RWhy don't you lie down and rest?$R;I'll have the medicine ready...$R;")?;
            ctx.play_sound(4001, false, 100, 50)?;
            ctx.wait(12000)?;
            ctx.say(
                131,
                "Ah... the fatigue is gone$R;$RThe medicine is also ready$R;",
            )?;
            if ctx.check_inventory(NORTHERN_ELIXIR, 1)? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::NortonElixir, false))?;
                ctx.give_item(NORTHERN_ELIXIR, 1, 0, 0)?;
                ctx.say(131, ELIXIR_GIVEN)?;
                return ctx.say_npc(0, 131, ELIXIR_OBTAINED);
            }
            ctx.say(131, ELIXIR_BAG_FULL)
        }
        2 => ctx.say(131, COME_AGAIN),
        _ => Ok(()),
    }
}

// ---- Queen's Audience Chamber (10067000) -------------------------------------------------------------------------

/// Beldegard (10000645), Queen's Audience Chamber (map 10067000): the Halloween choice, a skill point on the first
/// talk, and the Queen's Key for the job outfit quest from level 60.
pub const BELDEGARD: EventDef = event_def(
    10000645,
    "Script.M10067000.S10000645",
    EventKind::Npc,
    beldegard,
);

fn beldegard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::Started))? {
            ctx.say_npc_t(0, 0, "...$R;My name is Verdigarde$R;$RQueen who rules the Norton Dynasty.$R;$P...$R;$P...Your friend is still$R;imprisoned in that room.$R;$RNow, you have two paths to choose.$R;Save your friend, or abandon them.$R;Either choice is fine.$R;", "")?;
            if ctx
                .select(
                    "Choose whichever you prefer",
                    "",
                    &["Save my friend", "Abandon my friend"],
                )
                .await?
                == 1
            {
                ctx.say_npc_t(0, 0, "Head to the Magic Guild Headquarters.$R;There, you'll surely find$R;some kind of clue.$R;$RThe Magic Guild Headquarters is a$R;richly decorated building in blue and gold.$R;$PIf you get lost or don't know$R;what to do, ask the monk soldiers.$R;$RThey will guide you...$R;", "")?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(Wsj::SentToApprentice, true);
                    pc.c_mask.set_flag(Wsj::Started, false);
                })?;
                return ctx.warp(10065000, 52, 21);
            }
            ctx.say_npc_t(
                0,
                0,
                "Let everything return to nothing.$R;You were merely dreaming.$R;",
                "",
            )?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::Started, false))?;
            return ctx.warp(10023000, 131, 139);
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::TalkedToBerdgard))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::TalkedToBerdgard, true))?;
            ctx.skill_point_bonus(0, 1)?;
            ctx.say(131, "...$R;Adventurer from the continent, you've had a hard journey$R;$PMy name is Verdigarde$R;$RQueen of Norton$R;$P...Surprised? $RWhat you see is a holographic projection of me$R;$PBeneath your feet you can see the light flowing$R from inside the tower, can't you?$R;$RThis is the true capital of this kingdom, Norton City$R;$PUnfortunately, this is as far as you can go$R;$RFrom here on is$R the sacred territory of we Norton citizens, $Rwhich foreigners cannot see$R;")?;
            ctx.wait(2000)?;
            ctx.play_sound(3087, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(2000)?;
            ctx.say(131, "Skill Points increased by 1$R;")?;
            return ctx.say(131, "Your hidden potential has awakened$R;$PThank you for coming through the snow and ice to us, $Rthis is a small gift for you.$R;$POnly through training will you$R discover your hidden power, $Rand the gate to the sacred realm will open$R;$RNow go back$R;");
        }
        let (level, started) =
            ctx.pc_mut(|pc| (pc.level(), pc.c_mask.test_flag(NDFlags::JobOutfitQuest)))?;
        if level > 59 && !started {
            ctx.say(131, "...$R;$RMy name is Verdigarde$R;Queen of Norton$R;$PAdventurer!$R;Adventurer full of strength!$R;$RWould you like to do a job for me?$R;$PIf you swear to work for me,$R;I will give you the palace's treasures$R;")?;
            match ctx
                .select("Work for the Queen?", "", &["Enough", "Work for the Queen"])
                .await?
            {
                1 => ctx.say(
                    131,
                    "...$R;$RThen you have no reason to stay here$R;Go back$R;",
                )?,
                2 => {
                    // security: the quest flag is read again after the menu, so one key is given per character
                    if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::JobOutfitQuest))? {
                        return Ok(());
                    }
                    ctx.say(
                        131,
                        "What a brave adventurer$R;I'm so glad to hear that$R;$RTake this first$R;",
                    )?;
                    // gift: the first Queen's Key, guarded by JobOutfitQuest set right after
                    ctx.give_item(QUEENS_KEY, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::JobOutfitQuest, true))?;
                    ctx.say(131, "Got 'Queen's Key'$R;")?;
                    ctx.say(131, "This is the key to the 'Treasure Vault'$R;Use this key to open whichever chest you like$R;$RThis key is the reward I promised you$R;$PEvery time you do a job for me$R;I will give you another key$R;$PI've entrusted them to the Royal Guards$R;$RFor details, ask the female guards in the palace hall$R;")?;
                }
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "...$R;")
    })
}

// ---- Treasury (20013002) -----------------------------------------------------------------------------------------

/// One chest prize: the basic job, the item, the "Got" line, and whether the chest plays its open motion.
type Prize = (PcJob, u32, &'static str, bool);

/// Opens a Queen's Key chest: a Resurrection Potion the first time, then the prize for the PC's gender and basic
/// job. `cancel_is_wrong_key` makes "Do Nothing" end with the wrong-key line, as the Tippelet chest does.
async fn treasure_box(
    ctx: &mut ScriptCtx,
    title: &str,
    female: &[Prize],
    male: &[Prize],
    cancel_is_wrong_key: bool,
) -> ScriptResult {
    if ctx.count_item(QUEENS_KEY)? < 1 {
        return ctx.say(255, "The treasure chest is locked$R;");
    }
    if ctx
        .select(title, "", &["Do Nothing", "Use Queen's Key"])
        .await?
        != 2
    {
        if cancel_is_wrong_key {
            return wrong_key(ctx);
        }
        return Ok(());
    }
    if !ctx.check_inventory(RESURRECTION_POTION, 1)? {
        return ctx.say(255, "Your inventory is full!$R;");
    }
    let (first, gender, job) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(NDFlags::FirstJobOutfit),
            pc.gender,
            pc.job_basic(),
        )
    })?;
    if !first {
        ctx.play_sound(2420, false, 100, 50)?;
        ctx.npc_motion(ctx.event_id, 112)?;
        // security: the key is taken before the prize, so a key dropped during the select opens nothing
        ctx.take_item(QUEENS_KEY, 1)?;
        ctx.give_item(RESURRECTION_POTION, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::FirstJobOutfit, true))?;
        return ctx.say(255, "Got 'Resurrection Potion'$R;");
    }
    let prizes = if gender == PcGender::Female {
        female
    } else {
        male
    };
    let Some(&(_, item, got, motion)) = prizes.iter().find(|p| p.0 == job) else {
        return wrong_key(ctx);
    };
    ctx.play_sound(2420, false, 100, 50)?;
    if motion {
        ctx.npc_motion(ctx.event_id, 112)?;
    }
    // security: the key is taken before the prize, so a key dropped during the select opens nothing
    ctx.take_item(QUEENS_KEY, 1)?;
    ctx.give_item(item, 1, 0, 0)?;
    ctx.say(255, got)
}

fn wrong_key(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say(255, "Wrong key$R;")
}

const KETEL_FEMALE: [Prize; 9] = [
    (
        PcJob::RANGER,
        50027550,
        "Got 'Amazon Goggles (Female)'$R;",
        true,
    ),
    (PcJob::FARMASIST, 50026450, "Got 'Big Mouth Hat'$R;", true),
    (
        PcJob::WARLOCK,
        50026350,
        "Got 'Little Devil Nurse Cap'$R;",
        true,
    ),
    (PcJob::VATES, 50037051, "Got 'Cute Brimless Hat'$R;", true),
    (
        PcJob::SHAMAN,
        50014751,
        "Got 'Indigo Shrine Maiden Hakama (Tight)'$R;",
        false,
    ),
    (PcJob::WIZARD, 50036550, "Got 'Outing Headband'$R;", true),
    (PcJob::ARCHER, 50027350, "Got 'White Swan Hat'$R;", true),
    (PcJob::SCOUT, 50026150, "Got 'Purification Veil'$R;", true),
    (PcJob::SWORDMAN, 50026050, "Got 'Yaksha Helmet'$R;", true),
];

const KETEL_MALE: [Prize; 10] = [
    (PcJob::MERCHANT, 50036750, "Got 'Bazaar Headband'$R;", true),
    (
        PcJob::RANGER,
        50026550,
        "Got 'Goggle Mountaineer Hat'$R;",
        true,
    ),
    (
        PcJob::FARMASIST,
        50027450,
        "Got 'Genius Doctor Cap'$R;",
        true,
    ),
    (
        PcJob::TATARABE,
        50027650,
        "Got 'UV-Protection Sun Hat'$R;",
        true,
    ),
    (PcJob::VATES, 50036650, "Got 'Order Ribbon'$R;", true),
    (PcJob::SHAMAN, 50037151, "Got 'Plant-Dyed Eboshi'$R;", true),
    (PcJob::WIZARD, 50036950, "Got 'Magic Earmuffs'$R;", true),
    (PcJob::ARCHER, 50026250, "Got 'Black Swan Hat'$R;", true),
    (
        PcJob::SCOUT,
        50036850,
        "Got 'Unwavering Resolve Headband'$R;",
        true,
    ),
    (PcJob::SWORDMAN, 50027250, "Got 'Yaksha Mask'$R;", true),
];

/// Ketel's Treasure Box (12001113), Treasury (map 20013002): a headgear prize for a Queen's Key.
pub const KETEL_TREASURE_BOX: EventDef = event_def(
    12001113,
    "Script.M20013002.S12001113",
    EventKind::Npc,
    ketel_treasure_box,
);

fn ketel_treasure_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(treasure_box(
        ctx,
        "Open Kettel's treasure chest?",
        &KETEL_FEMALE,
        &KETEL_MALE,
        false,
    ))
}

const MARKET_FEMALE: [Prize; 10] = [
    (
        PcJob::FENCER,
        50064750,
        "Got 'Holy Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::SCOUT,
        50063550,
        "Got 'Silent Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::ARCHER,
        50064650,
        "Got 'White Swan Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::WIZARD,
        50063750,
        "Got 'Court Mage Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::SHAMAN,
        50063850,
        "Got 'Lush Straw Sandals (Female)'$R;",
        true,
    ),
    (
        PcJob::WARLOCK,
        50064050,
        "Got 'Nurse Shoes (Female)'$R;",
        true,
    ),
    (
        PcJob::TATARABE,
        50064150,
        "Got 'Female Artisan Sandals'$R;",
        true,
    ),
    (
        PcJob::FARMASIST,
        50064250,
        "Got 'Infirmary Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::RANGER,
        50065250,
        "Got 'Amazon Boots (Female)'$R;",
        true,
    ),
    (
        PcJob::MERCHANT,
        50065350,
        "Got 'Boudoir Maiden Boots (Female)'$R;",
        true,
    ),
];

const MARKET_MALE: [Prize; 8] = [
    (PcJob::FENCER, 50063450, "Got 'Holy Boots (Male)'$R;", true),
    (
        PcJob::ARCHER,
        50063650,
        "Got 'Black Swan Boots (Male)'$R;",
        true,
    ),
    (
        PcJob::WIZARD,
        50064851,
        "Got 'Court Mage Boots (Male)'$R;",
        true,
    ),
    (
        PcJob::SHAMAN,
        50064950,
        "Got 'Plant-Dyed Straw Sandals (Male)'$R;",
        true,
    ),
    (
        PcJob::TATARABE,
        50065050,
        "Got 'Artisan Sandals (Male)'$R;",
        true,
    ),
    (
        PcJob::FARMASIST,
        50065150,
        "Got 'Genius Doctor Flats (Male)'$R;",
        true,
    ),
    (
        PcJob::RANGER,
        50064350,
        "Got 'Mountaineer Boots (Male)'$R;",
        true,
    ),
    (PcJob::MERCHANT, 50060051, "Got 'Bazaar Shoes'$R;", true),
];

/// Market's Treasure Box (12001116), Treasury (map 20013002): a footwear prize for a Queen's Key.
pub const MARKET_TREASURE_BOX: EventDef = event_def(
    12001116,
    "Script.M20013002.S12001116",
    EventKind::Npc,
    market_treasure_box,
);

fn market_treasure_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    // intentional: this chest asks about Tipperet's chest
    Box::pin(treasure_box(
        ctx,
        "Open Tipperet's treasure chest?",
        &MARKET_FEMALE,
        &MARKET_MALE,
        false,
    ))
}

const TIPPELET_FEMALE: [Prize; 12] = [
    (
        PcJob::SWORDMAN,
        60002550,
        "Got 'Yaksha Armor (Female)'$R;",
        true,
    ),
    (
        PcJob::FENCER,
        60002850,
        "Got 'Holy Armor (Female)'$R;",
        true,
    ),
    (
        PcJob::SCOUT,
        50007850,
        "Got 'Silent Outfit (Female)'$R;",
        true,
    ),
    (
        PcJob::ARCHER,
        50009250,
        "Got 'White Swan Dress (Female)'$R;",
        true,
    ),
    (
        PcJob::WIZARD,
        50008050,
        "Got 'Court Mage Robes (Female)'$R;",
        true,
    ),
    (
        PcJob::SHAMAN,
        50008150,
        "Got 'Indigo Shrine Maiden Robes (Female)'$R;",
        true,
    ),
    (PcJob::VATES, 50009650, "Got 'Cute Robe (Female)'$R;", true),
    (
        PcJob::WARLOCK,
        50008350,
        "Got 'Little Devil Nurse Outfit (Female)'$R;",
        true,
    ),
    (
        PcJob::TATARABE,
        50008450,
        "Got 'Female Artisan Outfit'$R;",
        true,
    ),
    (
        PcJob::FARMASIST,
        50008550,
        "Got 'White Coat (Female)'$R;",
        true,
    ),
    (
        PcJob::RANGER,
        50009950,
        "Got 'Amazon Outfit (Female)'$R;",
        true,
    ),
    (
        PcJob::MERCHANT,
        60100050,
        "Got 'Boudoir Maiden Cheongsam (Female)'$R;",
        true,
    ),
];

const TIPPELET_MALE: [Prize; 12] = [
    (
        PcJob::SWORDMAN,
        60002750,
        "Got 'Yaksha Armor (Male)'$R;",
        true,
    ),
    (PcJob::FENCER, 60002650, "Got 'Holy Armor (Male)'$R;", true),
    (
        PcJob::SCOUT,
        50009150,
        "Got 'Silent Outfit (Male)'$R;",
        true,
    ),
    (
        PcJob::ARCHER,
        50007950,
        "Got 'Black Swan Outfit (Male)'$R;",
        true,
    ),
    (
        PcJob::WIZARD,
        50009350,
        "Got 'Court Mage Robes (Male)'$R;",
        true,
    ),
    (
        PcJob::SHAMAN,
        50009550,
        "Got 'Plant-Dyed Hunting Robe (Male)'$R;",
        true,
    ),
    (PcJob::VATES, 50008250, "Got 'Order Robe (Male)'$R;", true),
    (
        PcJob::WARLOCK,
        50009450,
        "Got 'Mystic Outfit (Male)'$R;",
        true,
    ),
    (
        PcJob::TATARABE,
        50009750,
        "Got 'Artisan Outfit (Male)'$R;",
        true,
    ),
    (
        PcJob::FARMASIST,
        50009850,
        "Got 'Genius Doctor Outfit (Male)'$R;",
        true,
    ),
    (
        PcJob::RANGER,
        50008650,
        "Got 'Mountaineer Jacket (Male)'$R;",
        true,
    ),
    (
        PcJob::MERCHANT,
        50008750,
        "Got 'Bazaar Jacket (Male)'$R;",
        true,
    ),
];

/// Tippelet's Treasure Box (12001114), Treasury (map 20013002): an outfit prize for a Queen's Key.
pub const TIPPELET_TREASURE_BOX: EventDef = event_def(
    12001114,
    "Script.M20013002.S12001114",
    EventKind::Npc,
    tippelet_treasure_box,
);

fn tippelet_treasure_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(treasure_box(
        ctx,
        "Open Tipperet's treasure chest?",
        &TIPPELET_FEMALE,
        &TIPPELET_MALE,
        true,
    ))
}

pub static EVENTS: &[EventDef] = &[
    FEMALE_MONK_255,
    FEMALE_MONK_256,
    ITEM_BOX,
    YOUNG_FEMALE_MONK_254,
    MAGIC_SHOP_CLERK,
    BELDEGARD,
    KETEL_TREASURE_BOX,
    MARKET_TREASURE_BOX,
    TIPPELET_TREASURE_BOX,
];
