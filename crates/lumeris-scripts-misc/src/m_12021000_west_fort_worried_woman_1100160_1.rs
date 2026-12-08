//! Dominion: West Fort townsfolk and symbol generators, Gunkan Island by day and night, and the airship from the
//! Island of the Tower Reaching the Heavens.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_map_core::content::odwar::ReviveResult;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;
use lumeris_scripts::flags::Jief;

const GARDEN_STAFF: &str = "Flying Garden Attendant";
const RESISTANCE: &str = "Resistance";
const REFUGEE_WOMAN: &str = "Refugee Woman";
const DARK_SPIRIT: &str = "Dark Spirit";
const UNDERGROUND: u32 = 22197000;
const WEST_FORT_WAR: u32 = 12021001;

// ---- West Fort (map 12021000) ----

/// Worried Woman (11001606), West Fort (map 12021000): talks about the orphan Nina.
pub const WORRIED_WOMAN: EventDef =
    event_def(11001606, "Script.M12021000.S11001606", EventKind::Npc, worried_woman);

fn worried_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "......That child, Nina's parents$R;shielded her from the DEM attack$R;and lost their lives......$R;$RSince then, Nina has been$R;like that......$R;$P......I heard she had$R;a brother in this town,$R;so I brought her here......$R;",
            "Worried Woman",
        )
    })
}

/// Wounded Man (11001608), West Fort (map 12021000): talks about his wounds.
pub const WOUNDED_MAN: EventDef = event_def(11001608, "Script.M12021000.S11001608", EventKind::Npc, wounded_man);

fn wounded_man(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            136,
            "Cough cough......$R;Need something from me?$R;$RAs you can see, from DEM's attack$R;my body is already in tatters......$R;$PI'd like to join the Resistance$R;and give those mechanical bastards$R;a good punch......$R;$RDamn it, my body just won't listen.$R;$P......Like this, I can't even$R;avenge my sister......$R;$RHow pathetic, I am......$R;",
            "Wounded Man",
        )
    })
}

/// Yorn (11001773), West Fort (map 12021000): argues with Thor.
pub const YORN: EventDef = event_def(11001773, "Script.M12021000.S11001773", EventKind::Npc, yorn);

fn yorn(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    const THOR: u32 = 11001774;
    Box::pin(async move {
        ctx.say_t(131, "Why did you come to$R;this side of the world?$R;", "Yorn")?;
        ctx.say_npc_t(
            THOR,
            131,
            "Why? ......You heard it too,$R;didn't you, that this world is$R;in big trouble right now.$R;",
            "Thor",
        )?;
        ctx.say_t(131, "I heard, but for us$R;honestly it's got nothing to do with us, right?$R;", "Yorn")?;
        ctx.say_npc_t(
            THOR,
            131,
            "What!?$R;......Hmph, just like I thought, the Titania$R;race only thinks about$R;themselves, huh.$R;",
            "Thor",
        )?;
        ctx.say_t(
            131,
            "Huh?$R;That way of speaking really gets on my nerves.$R;$RI'm different from the others!$R;If I didn't care, I wouldn't$R;have come all the way here......$R;",
            "Yorn",
        )?;
        ctx.say_npc_t(THOR, 131, "......You're not honest with yourself, are you.$R;", "Thor")?;
        ctx.say_t(112, "Shut up.$R;", "Yorn")
    })
}

// ---- West Fort war (map 12021001): symbol generators ----

/// Revives West Fort symbol `n` and reports the result; a failed revive says nothing.
async fn symbol_generator(ctx: &mut ScriptCtx, n: u8) -> ScriptResult {
    let msg = match ctx.odwar_revive_symbol(WEST_FORT_WAR, n)? {
        ReviveResult::Success => "(......beep)$R;$RWestfort Symbol$R;......preparing deployment.$R;",
        ReviveResult::StillTrash => "(......beep)$R;$RWestfort Symbol$R;......cannot deploy, obstruction detected.$R;",
        ReviveResult::NotDown => "(......beep)$R;$RWestfort Symbol$R;already deployed.$R;",
        ReviveResult::Faild => return Ok(()),
    };
    ctx.play_sound(2559, false, 100, 50)?;
    ctx.say_npc_t(0, 131, msg, "System")
}

/// Symbol No.1 Generator (11001711), West Fort (map 12021001): revives symbol 1.
pub const SYMBOL_1: EventDef =
    base_event!(11001711, "Script.M12021001.S11001711", Npc, symbol_generator(1));
/// Symbol No.2 Generator (11001717), West Fort (map 12021001): revives symbol 2.
pub const SYMBOL_2: EventDef =
    base_event!(11001717, "Script.M12021001.S11001717", Npc, symbol_generator(2));
/// Symbol No.3 Generator (11001714), West Fort (map 12021001): revives symbol 3.
pub const SYMBOL_3: EventDef =
    base_event!(11001714, "Script.M12021001.S11001714", Npc, symbol_generator(3));
/// Symbol No.4 Generator (11001712), West Fort (map 12021001): revives symbol 4.
pub const SYMBOL_4: EventDef =
    base_event!(11001712, "Script.M12021001.S11001712", Npc, symbol_generator(4));
/// Symbol No.5 Generator (11001713), West Fort (map 12021001): revives symbol 5.
pub const SYMBOL_5: EventDef =
    base_event!(11001713, "Script.M12021001.S11001713", Npc, symbol_generator(5));
/// Symbol No.6 Generator (11001715), West Fort (map 12021001): revives symbol 6.
pub const SYMBOL_6: EventDef =
    base_event!(11001715, "Script.M12021001.S11001715", Npc, symbol_generator(6));
/// Symbol No.7 Generator (11001716), West Fort (map 12021001): revives symbol 7.
pub const SYMBOL_7: EventDef =
    base_event!(11001716, "Script.M12021001.S11001716", Npc, symbol_generator(7));

// ---- Gunkan Island (map 12035000) ----

/// Flies to the Tower to Heaven; `speaker` is the NPC whose face shows on the lines.
async fn fly_to_tower(ctx: &mut ScriptCtx, speaker: u32) -> ScriptResult {
    if ctx.select("What to do?", "", &["Go back", "No"]).await? != 1 {
        return Ok(());
    }
    ctx.say_npc_t(speaker, 0, "......it'll shake.$R;$RJust hold on with your hands$R;and grip tight.$R;", GARDEN_STAFF)?;
    ctx.play_sound(2426, false, 100, 50)?;
    ctx.say_npc_t(speaker, 0, "......departing for the Tower to Heaven!$R;", GARDEN_STAFF)?;
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.show_effect_at(48, 158, 8066)?;
    ctx.wait(1980)?;
    ctx.warp(12058000, 128, 250)
}

/// Flying Garden Staff (11001591), Gunkan Island (map 12035000): flies to the Tower to Heaven.
pub const GUNKAN_GARDEN_STAFF: EventDef =
    base_event!(11001591, "Script.M10001626.S11001591", Npc, fly_to_tower(0));

/// Refugee Girl (11001630), Gunkan Island (map 12035000): is hungry.
pub const REFUGEE_GIRL: EventDef = event_def(11001630, "Script.M12035000.S11001630", EventKind::Npc, refugee_girl);

fn refugee_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
            ctx.say_t(111, "Big sis, big sis.$R;I'm hungry......$R;", "Refugee Girl")?;
        } else {
            ctx.say_t(111, "Big bro, big bro.$R;I'm hungry......$R;", "Refugee Girl")?;
        }
        ctx.say_npc_t(
            11001629,
            131,
            "Don't you have$R;snacks in your bag, sis?$R;$REat those.$R;You can have my share too.$R;",
            REFUGEE_WOMAN,
        )
    })
}

/// Refugee Woman (11001629), Gunkan Island (map 12035000): answers questions about Westfort, the refuge and DEM.
pub const REFUGEE_WOMAN_DAY: EventDef =
    event_def(11001629, "Script.M12035000.S11001629", EventKind::Npc, refugee_woman);

fn refugee_woman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Sigh......, this is troubling.$R;$RI wanted to take refuge at Westfort,$R;but ended up here......$R;$RI never thought I'd take$R;the wrong path......$R;",
            REFUGEE_WOMAN,
        )?;
        loop {
            match ctx.select("What to ask about?", "", &["About Westfort", "Refuge?", "About 'DEM'", "Never mind"]).await? {
                1 => ctx.say_t(
                    131,
                    "Huh......? Westfort?$R;$RWestfort is at$R;the westernmost end of this continent$R;and is the last stronghold of the Dominion clan.$R;$PIf we could ride that flying garden$R;over there, we'd arrive immediately.$R;$RBut a strong air current crossing the entire$R;continent has occurred,$R;so we can no longer fly with the flying garden......$R;$PIf you're going to$R;Westfort,$R;I'd like to say let us come with you$R;......$R;$RBut it seems safe enough here too,$R;so we'll just stay here for a while.$R;",
                    REFUGEE_WOMAN,
                )?,
                2 => ctx.say_t(
                    131,
                    "Yes......$R;$RRecently DEM's attacks$R;have become more intense.$R;So I brought my sister from the city we lived in$R;to take refuge.$R;",
                    REFUGEE_WOMAN,
                )?,
                3 => ctx.say_t(
                    131,
                    "You don't know anything?$R;$RDEM, also called the Machine Race,$R;is about to take over this country, the Dominion world.$R;$PThose guys are cold and merciless.$R;Our parents were killed by them......$R;",
                    REFUGEE_WOMAN,
                )?,
                4 => return Ok(()),
                _ => {}
            }
        }
    })
}

/// Offers the way down to Battleship Island Underground and warps to `(x, y)` there.
async fn underground_gate(ctx: &mut ScriptCtx, x: u8, y: u8) -> ScriptResult {
    if lumeris_scripts_quests::main_story::hook(ctx).await? {
        return Ok(());
    }
    ctx.say_t(
        131,
        "Beyond this point$R;leads to \"Battleship Island Underground\".$R;$R......You seem to have$R;the leader's permission to pass.$R;",
        RESISTANCE,
    )?;
    let go = ctx
        .select(
            "Proceed to \"Battleship Island Underground\"?",
            "",
            &["Go to \"Battleship Island Underground\"", "Stop"],
        )
        .await?;
    if go == 1 {
        ctx.warp(UNDERGROUND, x, y)?;
    }
    Ok(())
}

/// Resistance (11001592), Gunkan Island (map 12035000): gate to Battleship Island Underground.
pub const RESISTANCE_1592: EventDef =
    base_event!(11001592, "Script.M12035000.S11001592", Npc, underground_gate(104, 8));
/// Resistance (11001593), Gunkan Island (map 12035000): gate to Battleship Island Underground.
pub const RESISTANCE_1593: EventDef =
    base_event!(11001593, "Script.M12035000.S11001593", Npc, underground_gate(104, 8));

/// Resistance Mercenary (11001782), Gunkan Island (map 12035000): flies to Westfort.
pub const RESISTANCE_MERCENARY: EventDef =
    event_def(11001782, "Script.M12035000.S11001782", EventKind::Npc, resistance_mercenary);

fn resistance_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Go to Westfort?", "", &["Don't go", "Go"]).await? == 2 {
            ctx.say_npc_t(
                11001669,
                65535,
                "Then, let's go.$R;$RHold on tight$R;so you don't get thrown off!$R;",
                "Resistance Mercenary",
            )?;
            ctx.warp(12019000, 3, 79)?;
        }
        Ok(())
    })
}

/// Teleport (10001626), Gunkan Island (map 12035000): flies to the Tower to Heaven.
pub const TELEPORT: EventDef = base_event!(10001626, "Script.M10001626.S10001626", Npc, fly_to_tower(11001591));

// ---- Gunkan Island at night (map 12035001) ----

/// Dark Spirit (11001638), Gunkan Island at night (map 12035001): sends Dominion level 25+ to map 12020001.
pub const DARK_SPIRIT_NPC: EventDef = event_def(11001638, "Script.M12035001.S11001638", EventKind::Npc, dark_spirit);

fn dark_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.dominion_level())? >= 25 {
            ctx.say_t(
                131,
                "I am Isis, the Dark Spirit.$R;$RI tend to the souls of the$R;fallen Dominions...$R;",
                DARK_SPIRIT,
            )?;
            ctx.say_t(
                131,
                "...There is someone$R;who longs for you.$R;$RThey are telling me$R;$Rthey wish you would come to them.$R;",
                DARK_SPIRIT,
            )?;
            ctx.say_t(131, "What would you like to do?$R;", DARK_SPIRIT)?;
            if ctx.select("What will you do?", "", &["Take me there", "Nothing"]).await? == 1 {
                ctx.say_t(131, "Hehe! You too have become a slave to the power of darkness.$R;", DARK_SPIRIT)?;
                ctx.show_effect(5066)?;
                ctx.show_effect(5180)?;
                ctx.wait(990)?;
                ctx.warp(12020001, 2, 87)?;
            }
            return Ok(());
        }
        ctx.say_t(131, "I am Isis, the Dark Spirit.$R;$RI soothe the souls of the$R;slain Dominions...$R;", DARK_SPIRIT)?;
        ctx.say_t(
            131,
            "...There is someone$R;who misses you.$R;$RThey said they want you to come to them.$R;",
            DARK_SPIRIT,
        )
    })
}

/// Flying Garden Staff (11001594), Gunkan Island at night (map 12035001): no flights at night.
pub const NIGHT_GARDEN_STAFF: EventDef =
    event_def(11001594, "Script.M12035001.S11001594", EventKind::Npc, night_garden_staff);

fn night_garden_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;$R......Sorry, but we don't operate at night.$R;", GARDEN_STAFF)?;
        ctx.say_t(131, "......come back another time.$R;", GARDEN_STAFF)
    })
}

/// Graveyard (11001912), Gunkan Island at night (map 12035001): hides or shows the Dark Spirit for this client.
pub const GRAVEYARD: EventDef = event_def(11001912, "Script.M12035001.S11001912", EventKind::Npc, graveyard);

fn graveyard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Jief::UsedItem))? {
            ctx.npc_hide(11001638)
        } else {
            ctx.npc_show(11001638, 0)
        }
    })
}

/// Refugee Girl (11001632), Gunkan Island at night (map 12035001): asks how long they stay.
pub const REFUGEE_GIRL_NIGHT: EventDef =
    event_def(11001632, "Script.M12035001.S11001632", EventKind::Npc, refugee_girl_night);

fn refugee_girl_night(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(136, "Big sis, how long are we staying here?$R;", "Refugee Girl")?;
        ctx.say_npc_t(11001631, 135, "......Right.$R;$RA little while longer......I think.$R;", REFUGEE_WOMAN)
    })
}

/// Refugee Woman (11001631), Gunkan Island at night (map 12035001): vows to protect the girl.
pub const REFUGEE_WOMAN_NIGHT: EventDef =
    event_def(11001631, "Script.M12035001.S11001631", EventKind::Npc, refugee_woman_night);

fn refugee_woman_night(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(135, "......$R;$PI'll protect this child,$R;no matter what......$R;", REFUGEE_WOMAN)
    })
}

/// Resistance (11001595), Gunkan Island at night (map 12035001): gate to Battleship Island Underground.
pub const RESISTANCE_1595: EventDef =
    base_event!(11001595, "Script.M12035001.S11001595", Npc, underground_gate(8, 104));
/// Resistance (11001596), Gunkan Island at night (map 12035001): gate to Battleship Island Underground.
pub const RESISTANCE_1596: EventDef =
    base_event!(11001596, "Script.M12035001.S11001596", Npc, underground_gate(8, 104));

// ---- Island of the Tower Reaching the Heavens (map 12058000) ----

/// Flying Garden Staff (11001590), Island of the Tower Reaching the Heavens (map 12058000): airship to Battleship
/// Island for 100 gold.
pub const TOWER_GARDEN_STAFF: EventDef =
    event_def(11001590, "Script.M12058000.S11001590", EventKind::Npc, tower_garden_staff);

fn tower_garden_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "This is the airship to \"Battleship Island\".$R;$RAhead is $COa PvP-enabled area$CD.$R;$R$COLV5 and above$CD can engage in PvP.$R;Be careful of your surroundings.$R;",
            GARDEN_STAFF,
        )?;
        if ctx.select("Take the airship to Battleship Island", "", &["Don't want to ride yet", "Ride the airship (100G)"]).await?
            != 2
        {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            if pc.gold() < 100 {
                return false;
            }
            pc.set_gold(pc.gold() - 100);
            true
        })?;
        if !paid {
            return ctx.say_npc_t(10000023, 131, "What......$R;No money!$R;$RGet out of here$R;", GARDEN_STAFF);
        }
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc_t(0, 0, "Paid 100G!$R;", "")?;
        ctx.say_npc_t(0, 0, "......it's shaking.$R;$RDon't fall off, okay?$R;", GARDEN_STAFF)?;
        ctx.play_sound(2426, false, 100, 50)?;
        ctx.say_npc_t(0, 0, "......departing for Battleship Island!$R;", GARDEN_STAFF)?;
        ctx.play_sound(2438, false, 100, 50)?;
        ctx.show_effect_at(128, 252, 8066)?;
        ctx.wait(1980)?;
        ctx.warp(12035000, 48, 159)
    })
}

pub static EVENTS: &[EventDef] = &[
    WORRIED_WOMAN,
    WOUNDED_MAN,
    YORN,
    SYMBOL_1,
    SYMBOL_2,
    SYMBOL_3,
    SYMBOL_4,
    SYMBOL_5,
    SYMBOL_6,
    SYMBOL_7,
    GUNKAN_GARDEN_STAFF,
    REFUGEE_GIRL,
    REFUGEE_WOMAN_DAY,
    RESISTANCE_1592,
    RESISTANCE_1593,
    RESISTANCE_MERCENARY,
    TELEPORT,
    DARK_SPIRIT_NPC,
    NIGHT_GARDEN_STAFF,
    GRAVEYARD,
    REFUGEE_GIRL_NIGHT,
    REFUGEE_WOMAN_NIGHT,
    RESISTANCE_1595,
    RESISTANCE_1596,
    TOWER_GARDEN_STAFF,
];
