//! Pirate's Mansion, Northalin Cape, the North Central Mountain Range, the Igloo General Stores and the North
//! Plateau: the Assassin exam merchant, the furniture craftsman, the Norsen border guards, shops, signposts and talk.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    BBDLFlags, BFGYFlags, BFHJFlags, FGarden, JJJRFlags, Job2X_03, Job2X_11, Knights,
};

// ---- Pirate's Mansion: Sleeping Pirate (11000807) ---------------------------------------------------------------

/// Sleeping Pirate (11000807), Pirate's Mansion (map 30131002): talks in his sleep.
pub const SLEEPING_PIRATE: EventDef = event_def(
    11000807,
    "Script.M30131002.S11000807",
    EventKind::Npc,
    sleeping_pirate,
);

fn sleeping_pirate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first line is ever said
        if ctx.random(1, 1)? == 1 {
            return ctx.say(
                255,
                "Boss, sew up this torn spot for me.$R;Okay... okay...$R;",
            );
        }
        ctx.say(
            255,
            "Boss, replace the cotton inside for me.$R;Okay... okay...$R;",
        )
    })
}

// ---- Northalin Cape: Dark Merchant (11000257) -------------------------------------------------------------------

const MEDICINE_3: u32 = 10000351;
const COOL_HINT: &str = "The hint I can give you is$R;'A way to cool down'!$R;";
const DONT_WORRY: &str = "Don't worry! The hint I can give you is$R;'A way to cool down'!$R;";

/// Dark Merchant (11000257), Northalin Cape (map 10001000): third question and medicine of the Assassin exam, and
/// shop 81.
pub const DARK_MERCHANT: EventDef = event_def(
    11000257,
    "Script.M10001000.S11000257",
    EventKind::Npc,
    dark_merchant,
);

/// Hands out the third exam medicine when it fits, otherwise records that it is still owed. `pass` also marks the
/// third question as answered.
fn give_medicine_3(ctx: &mut ScriptCtx, pass: bool) -> ScriptResult {
    if ctx.check_inventory(MEDICINE_3, 1)? {
        // gift: exam item of the Assassin job change, only while the exam flags are set
        ctx.give_item(MEDICINE_3, 1, 0, 0)?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Job2X_03::MissedMedicine3, false);
            if pass {
                pc.c_mask.set_flag(Job2X_03::Question3Correct, true);
            }
            pc.c_mask.set_flag(Job2X_03::Question4Wrong, false);
        })?;
        ctx.say(131, "Got 1 'Assassin's Secret Medicine 3'!$R;")?;
        ctx.say(135, COOL_HINT)?;
        return ctx.say(135, DONT_WORRY);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::MissedMedicine3, true))?;
    ctx.say(
        135,
        "Your luggage is too full.$R;I can't give you the item.$R;",
    )
}

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (q4_wrong, q3_right, q3_wrong, missed, q1_right, q2_right, started) =
            ctx.pc_mut(|pc| {
                let c = |f| pc.c_mask.test_flag(f);
                (
                    c(Job2X_03::Question4Wrong),
                    c(Job2X_03::Question3Correct),
                    c(Job2X_03::Question3Wrong),
                    c(Job2X_03::MissedMedicine3),
                    c(Job2X_03::Question1Correct),
                    c(Job2X_03::Question2Correct),
                    c(Job2X_03::JobChangeStarted),
                )
            })?;
        if q4_wrong || q3_right {
            // security: once the third answer is recorded the medicine has been given, so a lost or sold one is not
            // replaced and cannot be farmed
            if q3_right {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question4Wrong, false))?;
                return ctx.say(135, DONT_WORRY);
            }
            return give_medicine_3(ctx, false);
        }
        if q3_wrong {
            return ctx.say(135, "Please listen to the hint again and come back!$R;");
        }
        if missed {
            return give_medicine_3(ctx, true);
        }
        if q1_right && q2_right {
            ctx.say(
                135,
                "Heh heh heh...... finally my turn?$R;$PCome on! Don't be shy!$R;How have you been lately?$R;",
            )?;
            match ctx
                .select(
                    "What do you want to answer?",
                    "",
                    &["About the same", "Busy", "So-so"],
                )
                .await?
            {
                1 => {
                    ctx.say(135, "Good, that means YES.$R;$RTake this with you.$R;")?;
                    give_medicine_3(ctx, true)?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question3Wrong, true))?;
                    ctx.say(135, "Whatever it is, take it slow!$R;")?;
                }
                3 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question3Wrong, true))?;
                    ctx.say(135, "Hmm$R;")?;
                }
                _ => {}
            }
            return Ok(());
        }
        if started {
            return ctx.say(135, "Hmm? Password?$R;What do you mean?$R;");
        }
        ctx.say(
            135,
            "Heh heh heh......$R;$RIs entering the Norsen Kingdom difficult?$R;",
        )?;
        if ctx
            .select("Want to buy that?", "", &["Buy", "Don't buy"])
            .await?
            == 1
        {
            ctx.open_shop_buy(81).await?;
            ctx.say(135, "Oh! Thanks!$R;")?;
        }
        Ok(())
    })
}

// ---- Northalin Cape: Furniture Craftsman (11000798) -------------------------------------------------------------

const COTTAGE: u32 = 30001200;
const GARDEN_KEY: u32 = 10022700;

/// Furniture Craftsman (11000798), Northalin Cape (map 10001000): furniture shop 158 and a free cottage for a
/// Flying Garden owner.
pub const FURNITURE_CRAFTSMAN: EventDef = event_def(
    11000798,
    "Script.M10001000.S11000798",
    EventKind::Npc,
    furniture_craftsman,
);

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(BFHJFlags::TalkedToFurnitureMaker))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(BFHJFlags::TalkedToFurnitureMaker, true))?;
            ctx.say(
                131,
                "Customer!$R;Is this your first time here?$R;$RI am the top furniture craftsman$R;for flying garden items.$R;If you like this kind of stuff,$R please come again often!$R;",
            )?;
            if ctx
                .select(
                    "What would you like to do?",
                    "",
                    &["Buy furniture", "Nothing"],
                )
                .await?
                == 1
            {
                ctx.open_shop_buy(158).await?;
            }
        }
        let (has_key_flag, got_house) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(FGarden::GotGardenKey),
                pc.a_mask.test_flag(JJJRFlags::GotSmallHouse),
            )
        })?;
        if has_key_flag && !got_house && ctx.count_item(GARDEN_KEY)? >= 1 {
            ctx.say(
                131,
                "Wow, that's the 'Flying Garden Key'.$R;$RSo that means you own a flying garden.$R;Still so young, you're really capable!$R;When I was your age,$R;I was just wandering aimlessly.$R;Today's young people are amazing.$R;$PSo as your big brother,$R;let me give a gift to a capable junior.$R;$RAlthough it's a gift,$R;it's not just any small thing.$R;$PHaha, I'll give you a gift,$R;one 'Cottage'!!$R;",
            )?;
            if !ctx.check_inventory(COTTAGE, 1)? {
                return ctx.say(131, "Reduce your luggage and come back.$R;");
            }
            ctx.say(131, "The 'Cottage' is rather heavy. Can you carry it?$R;")?;
            if ctx
                .select(
                    "What would you like to do?",
                    "",
                    &["Tidy up first", "Receive the cottage"],
                )
                .await?
                != 2
            {
                return Ok(());
            }
            // security: the once-flag and the bag room are checked again after the menu, so a second window cannot
            // take a second cottage
            if ctx.pc_mut(|pc| pc.a_mask.test_flag(JJJRFlags::GotSmallHouse))?
                || !ctx.check_inventory(COTTAGE, 1)?
            {
                return Ok(());
            }
            // gift: the cottage comes once; GotSmallHouse is set with the give and blocks this branch
            ctx.give_item(COTTAGE, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(JJJRFlags::GotSmallHouse, true))?;
            ctx.say(131, "For remodeling, demolishing your house, or buying furniture$R;you're welcome at our store!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say(131, "Got the 'Cottage'$R;");
        }
        ctx.say(131, "Furniture, won't you take a look at the furniture?$R;Prices are the same as 20 years ago!$R;")?;
        if ctx
            .select(
                "What would you like to do?",
                "",
                &["Buy furniture", "Nothing"],
            )
            .await?
            == 1
        {
            ctx.open_shop_buy(158).await?;
        }
        Ok(())
    })
}

// ---- Northalin Cape: Norton Border Guard (11000056) -------------------------------------------------------------

const BRONZE_BADGE: u32 = 10009500;
const SILVER_BADGE: u32 = 10009600;
const BADGE_TALK: &str = "Oh?$R;That's a 'Bronze Badge', isn't it?$R;$RIt's quite popular in Norsen,$R;the 'Silver Badge'.$R;$PI've already collected enough items$R;to obtain the silver badge......$R;$RIf you have 10 bronze badges,$R;you can also exchange them for a silver badge.$R;";

/// Norton Border Guard (11000056), Northalin Cape (map 10001000): trades 10 Bronze Badges for a Silver Badge.
pub const BADGE_GUARD: EventDef = event_def(
    11000056,
    "Script.M10001000.S11000056",
    EventKind::Npc,
    badge_guard,
);

fn badge_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let bronze = ctx.count_item(BRONZE_BADGE)?;
        if bronze < 1 {
            return ctx.say(
                131,
                "Ahead is the Norsen Kingdom.$R;Members of the Aclonia Combined Knights Northern Army$R;or holders of the 'Norton Entry Permit'$R;are the only ones allowed entry.$R;",
            );
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(BFHJFlags::TalkedToNortonBorderGuard))?
            || bronze < 10
        {
            ctx.say(131, BADGE_TALK)?;
            return ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_flag(BFHJFlags::TalkedToNortonBorderGuard, true)
            });
        }
        ctx.say(
            131,
            "Exchange 10 'Bronze Badges'$R;for 1 'Silver Badge'?$R;",
        )?;
        if ctx
            .select("Exchange?", "", &["Exchange", "Don't exchange"])
            .await?
            != 1
        {
            return Ok(());
        }
        if !ctx.check_inventory(SILVER_BADGE, 1)? {
            return ctx.say(131, "Looks like you have too many items.$R;");
        }
        // security: the badges are counted again after the menu and swapped in one step
        if !ctx.exchange(&[(BRONZE_BADGE, 10)], &[(SILVER_BADGE, 1)])? {
            return Ok(());
        }
        ctx.say(
            131,
            "Gave 10 'Bronze Badges'$R;and got 1 'Silver Badge'!$R;",
        )?;
        ctx.say(131, "Well then, good luck!$R;")
    })
}

// ---- Northalin Cape: Norton Border Guard (11000057) -------------------------------------------------------------

const KNIGHTS_CERTIFICATE: u32 = 10041600;
const ENTRY_PERMIT: u32 = 10042100;

/// Norton Border Guard (11000057), Northalin Cape (map 10001000): checks the Northern Army certificate or takes the
/// Norsen entry permit.
pub const PERMIT_GUARD: EventDef = event_def(
    11000057,
    "Script.M10001000.S11000057",
    EventKind::Npc,
    permit_guard,
);

fn permit_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (skill, name, checked, north) = ctx.pc_mut(|pc| {
            (
                pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706),
                pc.name.clone(),
                pc.c_mask.test_flag(Knights::NorthBorderCheckDone),
                pc.c_mask.test_flag(Knights::JoinedNorthArmy),
            )
        })?;
        if skill {
            return ctx.say(
                131,
                &format!("Oh!$R;Isn't this {name}!$R;$RPlease come in.$R;"),
            );
        }
        if checked {
            return ctx.say(131, "Good work! You may pass.$R;");
        }
        if north {
            ctx.say(
                131,
                "You belong to the Aclonia Combined Knights'$R;'Northern Army', right?$R;$RPlease show your 'Norsen Knights' Certificate'.$R;",
            )?;
            if ctx
                .select(
                    "Show the knights' certificate?",
                    "",
                    &["Show", "Don't show"],
                )
                .await?
                == 1
            {
                if ctx.count_item(KNIGHTS_CERTIFICATE)? >= 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::NorthBorderCheckDone, true))?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(
                        131,
                        "Alright, no problem!!$R;$RFrom now on you can pass through without showing the certificate.$R;",
                    );
                }
                ctx.say(131, "It seems you don't have a knights' certificate.$R;")?;
            }
        }
        if ctx.count_item(ENTRY_PERMIT)? >= 1 {
            ctx.say(131, "Please show your 'Norsen Entry Permit'.$R;")?;
            match ctx
                .select("Show entry permit?", "", &["Show", "Don't show"])
                .await?
            {
                1 => {
                    // security: the permit is counted again after the menu
                    if ctx.count_item(ENTRY_PERMIT)? < 1 {
                        return Ok(());
                    }
                    ctx.play_sound(2040, false, 100, 50)?;
                    ctx.take_item(ENTRY_PERMIT, 1)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::NorthBorderCheckDone, true))?;
                    ctx.say(
                        131,
                        "Alright, no problem!!$R;$RWe will collect your entry permit.$R;From now on you can pass through without showing the certificate.$R;",
                    )?;
                }
                2 => {
                    ctx.play_sound(2041, false, 100, 50)?;
                    ctx.say(
                        131,
                        "If you don't show it, you can't pass.$R;$RSo please show your permit.$R;",
                    )?;
                }
                _ => {}
            }
            return Ok(());
        }
        ctx.say(
            131,
            "If you are not a member of the Aclonia$R;Combined Knights Northern Army$R;or an adventurer holding the 'Norsen Entry Permit',$R;you cannot enter the Norsen Kingdom.$R;$PPlease turn back.$R;",
        )
    })
}

// ---- Northalin Cape: Norton Border Guard (11000172) -------------------------------------------------------------

/// Norton Border Guard (11000172), Northalin Cape (map 10001000): warns about the polar bear habitat.
pub const BEAR_GUARD: EventDef = event_def(
    11000172,
    "Script.M10001000.S11000172",
    EventKind::Npc,
    bear_guard,
);

fn bear_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Beyond here is the 'Polar Bear'$R;habitat, a dangerous zone.$R;$RYou'd better turn back quickly!$R;$P......I'm just warning you.$R;$RIt's not a forbidden area,$R;so I can't stop you.$R;",
        )?;
        let opts = [
            "What is a 'Polar Bear'?",
            "Any other info?",
            "Nothing to ask",
        ];
        match ctx.select("Want to ask something?", "", &opts).await? {
            1 => ctx.say(
                131,
                "Polar bears are extremely vicious white bears.$R;Strong and aggressive toward humans.$R;$REvery year there are victims, so be careful.$R;",
            ),
            2 => ctx.say(
                131,
                "Sometimes you can find footprints even bigger than polar bears.$R;$RWhat on earth could those footprints be?$R;",
            ),
            _ => Ok(()),
        }
    })
}

// ---- Northalin Cape: Olga (11000089) ----------------------------------------------------------------------------

/// Olga (11000089), Northalin Cape (map 10001000): transport quest texts and talk about Norsen Island.
pub const OLGA: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Do you have something to deliver to me?$R;You're so young yet so capable.$R;Thank you very much.$R;",
        transport: "Then I'll be counting on you.$R;",
        transport_dest: "Did you bring something for me?$R;You're so young, but you're really impressive, miss.$R;Thank you very much.$R;",
        transport_complete_src: "You've already delivered it for me!?$R;Really, thank you!$R;$RPlease go to the quest service desk to collect your reward!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000089, "Script.M10001000.S11000089", EventKind::Npc, olga)
};

fn olga(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first line is ever said
        match ctx.random(1, 1)? {
            1 => ctx.say(
                131,
                "If you look north from here, you'll see Norsen Island.$R;Norsen Island is very cold, so be sure to keep warm.$R;",
            ),
            2 => ctx.say(
                131,
                "You ask me if I'm cold?$R;I just rely on being energetic.$R;As long as I have energy, even snow isn't a problem.$R;",
            ),
            _ => Ok(()),
        }
    })
}

// ---- Northalin Cape: Schmbel (11000430) -------------------------------------------------------------------------

const ENERGY_WATER: u32 = 10001804;

/// Schmbel (11000430), Northalin Cape (map 10001000): drinks Energy Water when offered.
pub const SCHMBEL: EventDef = event_def(
    11000430,
    "Script.M10001000.S11000430",
    EventKind::Npc,
    schmbel,
);

fn schmbel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(ENERGY_WATER)? < 1 {
            return ctx.say(111, "......$R;");
        }
        ctx.say(361, "Coo coo~!$R;")?;
        match ctx
            .select(
                "Give it some Energy Water?",
                "",
                &["It's so cute, give it!", "Don't give"],
            )
            .await?
        {
            1 => {
                // security: the water is counted again after the menu
                if ctx.count_item(ENERGY_WATER)? < 1 {
                    return Ok(());
                }
                ctx.say(361, "Coo~~!$R;")?;
                ctx.take_item(ENERGY_WATER, 1)?;
                ctx.say(131, "Eating the 'Energy Water' so happily!$R;")
            }
            2 => ctx.say(111, "Coo......$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Northalin Cape: Signposts (12002000, 12002001, 12002002) ---------------------------------------------------

/// Signpost (12002000), Northalin Cape (map 10001000): shows the road directions.
pub const SIGNPOST_BRIDGE: EventDef = event_def(
    12002000,
    "Script.M10001000.S12002000",
    EventKind::Npc,
    signpost_bridge,
);

fn signpost_bridge(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "North: Norsen Suspension Bridge$R;South: Snowp Mountain Path$R;",
        )
    })
}

/// Signpost (12002001), Northalin Cape (map 10001000): shows the road directions.
pub const SIGNPOST_COAST: EventDef = event_def(
    12002001,
    "Script.M10001000.S12002001",
    EventKind::Npc,
    signpost_coast,
);

fn signpost_coast(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "North: Norton Suspension Bridge$R;East Coast$R;South: Snowp Mountain Path$R;",
        )
    })
}

/// Signpost (12002002), Northalin Cape (map 10001000): shows the road direction and a crab recipe on the back.
pub const SIGNPOST_RECIPE: EventDef = event_def(
    12002002,
    "Script.M10001000.S12002002",
    EventKind::Npc,
    signpost_recipe,
);

fn signpost_recipe(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "West: Snowp Snowfield$R;")?;
        if ctx
            .select(
                "Something is written on the back...",
                "",
                &["Take a look!", "Don't look!"],
            )
            .await?
            == 1
        {
            ctx.say(
                131,
                "Stir-fry 'Crab Meat' with 'Butter'.$R;$PPut the 'Crab Meat' in a large pot.$R;Add an appropriate amount of water.$R;$PThen add 'Bones'.$R;Boil for two or three hours.$R;$PEat together with 'Breadfruit'$R;and it's delicious.$R;",
            )?;
        }
        Ok(())
    })
}

// ---- Northalin Cape: Village Veterinarian (11000400) ------------------------------------------------------------

const SCHMBEL_ID: u32 = 11000430;

/// Village Veterinarian (11000400), Northalin Cape (map 10001000): restores a partner's mood once a day for famous
/// adventurers.
pub const VILLAGE_VET: EventDef = event_def(
    11000400,
    "Script.M10001000.S11000400",
    EventKind::Npc,
    village_vet,
);

fn village_vet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.fame())? < 10 {
            ctx.say(131, "Yes, isn't it nice?$R;")?;
            return ctx.say_npc_t(SCHMBEL_ID, 361, "Moo~!$R;Moo! Moo moo~!$R;", "Shamber");
        }
        ctx.say(131, "Yes, isn't it nice?$R;")?;
        ctx.say_npc(SCHMBEL_ID, 361, "Coo coo~!$R;Coo coo coo! Coo coo~!$R;")?;
        ctx.say(131, "Ah, would you like to heal your pet too?$R;")?;
        if ctx
            .select("What would you like to do?", "", &["Heal pet", "Nothing"])
            .await?
            == 1
        {
            // partner mood +1, once per day per NPC
            ctx.restore_partner_mood_via_script(11000400, 1)?;
        }
        Ok(())
    })
}

// ---- North Central Mountain Range (South Side): Legendary Treasure Box (11001770) -------------------------------

/// Legendary Treasure Box (11001770), North Central Mountain Range South Side (map 10050000): does nothing.
pub const LEGENDARY_TREASURE_BOX: EventDef = event_def(
    11001770,
    "Script.M10050000.S11001770",
    EventKind::Npc,
    legendary_treasure_box,
);

fn legendary_treasure_box(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- North Central Mountain Range (South Side): Strolling Ais (11000345) ----------------------------------------

const ICE_LIGHT_FLOWER: u32 = 50035651;
const HAPPINESS_FLOWER: u32 = 50035600;

/// Strolling Ais (11000345), North Central Mountain Range South Side (map 10050000): freezes a Happiness Flower
/// Ornament into an Ice Light Flower for a Ranger's job change.
pub const STROLLING_AIS: EventDef = event_def(
    11000345,
    "Script.M10050000.S11000345",
    EventKind::Npc,
    strolling_ais,
);

fn strolling_ais(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, job) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(Job2X_11::JobChangeStarted), pc.job))?;
        if started && ctx.count_item(ICE_LIGHT_FLOWER)? == 0 && job == PcJob::RANGER {
            return freeze_flower(ctx).await;
        }
        ctx.say(131, "Hello~$R;$RI'm taking a walk, la la la~♪$R;")
    })
}

/// Turns the Happiness Flower Ornament into the Ice Light Flower while the PC is in marionette form.
async fn freeze_flower(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "Eh?$R;Looking for the 'Ice Light Flower'?$R;$RThe Ice Spirit Flower is a 'Happiness Flower Ornament' frozen by magic$R;$PMany have come to our island...$R;$RBut as long as you have a Happiness Flower Ornament$R;I can freeze it with magic and make one for you$R;",
    )?;
    if ctx
        .select("What to do?", "", &["Please do", "No thanks"])
        .await?
        != 1
    {
        return Ok(());
    }
    if ctx.count_item(HAPPINESS_FLOWER)? < 1 {
        return ctx.say(131, "Then bring the Happiness Flower Ornament$R;");
    }
    if !ctx.check_inventory(ICE_LIGHT_FLOWER, 1)? {
        return ctx.say(131, "You have too many items$R;");
    }
    if ctx.pc_mut(|pc| pc.marionette.is_none())? {
        return ctx.say(
            131,
            "Yes...the Ice Light Flower is a very sensitive flower$R;$RBecause people's hands are too warm$R;it would melt$R;$PSo I'll give it to you in marionette form~$R;",
        );
    }
    // security: the ornament is taken and the flower given in one step
    if !ctx.exchange(&[(HAPPINESS_FLOWER, 1)], &[(ICE_LIGHT_FLOWER, 1)])? {
        return Ok(());
    }
    ctx.show_effect(8028)?;
    ctx.say(131, "Ah, that's right!$R;")?;
    ctx.say(
        131,
        "'Happiness Flower Ornament' became 'Ice Light Flower'!$R;",
    )
}

// ---- Igloo General Store: General Store (11000209) --------------------------------------------------------------

/// General Store (11000209), Igloo General Store (map 30171000): shop 80.
pub const IGLOO_GENERAL_STORE: EventDef = event_def(
    11000209,
    "Script.M30171000.S11000209",
    EventKind::Npc,
    igloo_general_store,
);

fn igloo_general_store(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Welcome!$RIt's amazing you came to a place like this$R;$PAs you can see, since this place is remote,$Rthere aren't many good products, but take a look$R;",
        )?;
        match ctx
            .select("Buy something?", "", &["Buy", "Sell", "Do nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(80).await,
            2 => ctx.open_shop_sell(80).await,
            _ => Ok(()),
        }
    })
}

// ---- Igloo General Store (Northern Dungeon): Panicked Merchant (11000217) ---------------------------------------

const VALERIA_SOUP: u32 = 10002204;

/// Panicked Merchant (11000217), Igloo General Store (map 30171001): opens shop 107 for a Valeria Soup.
pub const PANICKED_MERCHANT: EventDef = event_def(
    11000217,
    "Script.M30171001.S11000217",
    EventKind::Npc,
    panicked_merchant,
);

/// Takes one Valeria Soup and opens the shop.
async fn soup_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("Welcome!", "", &["Buy", "Do nothing"]).await? != 1 {
        return Ok(());
    }
    // security: the soup is counted again after the menu, so the shop never opens for free
    if ctx.count_item(VALERIA_SOUP)? < 1 {
        return Ok(());
    }
    ctx.take_item(VALERIA_SOUP, 1)?;
    ctx.open_shop_buy(107).await?;
    ctx.say(
        131,
        "If you need anything else$R;just bring some Valeria Soup$R;$RI'll be waiting$R;",
    )
}

fn panicked_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(BBDLFlags::TalkedToPanickedMerchant))?;
        let soup = ctx.count_item(VALERIA_SOUP)? >= 1;
        if talked && soup {
            return soup_shop(ctx).await;
        }
        if !soup {
            return ctx.say(
                131,
                "Freezing to death…$R;$RAh! I really want some Valeria Soup$R;",
            );
        }
        ctx.say(131, "Is that Valeria Soup?$R;$RCould you give it to me?$R;")?;
        match ctx
            .select("What to do?", "", &["Give it", "Don't give"])
            .await?
        {
            1 => {
                ctx.pc_mut(|pc| {
                    pc.c_mask
                        .set_flag(BBDLFlags::TalkedToPanickedMerchant, true)
                })?;
                ctx.say(
                    131,
                    "Valeria Soup$R;$Ris really delicious$R;Aside from the toxic ingredients$R;there's nothing to complain about$R;$PThank you so much$R;$RI can't really call it a thank-you gift,$R;but take a look at my goods$R;",
                )?;
                soup_shop(ctx).await
            }
            2 => ctx.say(131, "Ugh! That's too much$R;"),
            _ => Ok(()),
        }
    })
}

// ---- North Plateau: Mocamoca Heat Pack Vendor (11000198) --------------------------------------------------------

/// Mocamoca Heat Pack Vendor (11000198), North Plateau (map 10049000): introduces the Warm Stone, then shop 79.
pub const HEAT_PACK_VENDOR: EventDef = event_def(
    11000198,
    "Script.M10049000.S11000198",
    EventKind::Npc,
    heat_pack_vendor,
);

fn heat_pack_vendor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(BFGYFlags::TalkedToHeatPackVendor))? {
            ctx.say(
                131,
                "Hachoo…oh my…freezing to death$R;Oh! A customer! Would you like to buy Norton's specialty$R'Warm Stone'?$R;$PAs long as you have a 'Warm Stone'$Reven in this cold Norton$Ryou can stay warm.$R;$RI also use it all the time, otherwise I'd freeze stiff$R;",
            )?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(BFGYFlags::TalkedToHeatPackVendor, true));
        }
        match ctx
            .select(
                "Welcome…freezing to death",
                "",
                &["Buy", "Sell", "Do nothing"],
            )
            .await?
        {
            1 => ctx.open_shop_buy(79).await,
            2 => ctx.open_shop_sell(79).await,
            _ => Ok(()),
        }
    })
}

// ---- North Plateau: Norton Monks (11000197, 11000196) -----------------------------------------------------------

/// Norton Female Monk (11000197), North Plateau (map 10049000): warns about the cold.
pub const NORTON_FEMALE_MONK: EventDef = event_def(
    11000197,
    "Script.M10049000.S11000197",
    EventKind::Npc,
    norton_female_monk,
);

fn norton_female_monk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Norton is very cold$R;$RPlease prepare first, otherwise you'll freeze stiff$R;",
        )
    })
}

/// Norton Monk (11000196), North Plateau (map 10049000): points the way to Norton City.
pub const NORTON_MONK: EventDef = event_def(
    11000196,
    "Script.M10049000.S11000196",
    EventKind::Npc,
    norton_monk,
);

fn norton_monk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "This is Norton Island$R;$RGo north along this street$Rand you'll reach Norton City, the kingdom's capital$R;$PThe monsters there are much tougher than on the continent$RYou'd better be mentally prepared$R;",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    SLEEPING_PIRATE,
    DARK_MERCHANT,
    FURNITURE_CRAFTSMAN,
    BADGE_GUARD,
    PERMIT_GUARD,
    BEAR_GUARD,
    OLGA,
    SCHMBEL,
    SIGNPOST_BRIDGE,
    SIGNPOST_COAST,
    SIGNPOST_RECIPE,
    VILLAGE_VET,
    LEGENDARY_TREASURE_BOX,
    STROLLING_AIS,
    IGLOO_GENERAL_STORE,
    PANICKED_MERCHANT,
    HEAT_PACK_VENDOR,
    NORTON_FEMALE_MONK,
    NORTON_MONK,
];
