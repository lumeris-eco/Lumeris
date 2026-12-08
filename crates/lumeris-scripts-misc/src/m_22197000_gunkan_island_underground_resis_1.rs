//! Dominion: Gunkan Island Underground talk, quest counter and a horn-gated shop, the Underground Water Treatment
//! Facility, the Rajomon Corridor siege staff and supplier, the Refugee Tent and Camp Tent inns with their day/night
//! toggle, the Helsvark way back and the Dominion teleport points.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Emojie00;

const RECEPTION: &str = "Resistance Reception";
const RESEARCHER_A: &str = "Resistance Researcher A";
const RESEARCHER_B: &str = "Resistance Researcher B";
const WOUNDED: &str = "Resistance Wounded Soldier";
const DOCTOR: &str = "Resistance Doctor";
const WEAPONS: &str = "Weapons Merchant";
const DOGA: &str = "Supplier Doga";
const INN: &str = "Inn";
const CAMP: &str = "Camp Tent";
const SPY: &str = "Resistance Spy";

const RESEARCHER_A_ID: u32 = 11002027;
const RESEARCHER_B_ID: u32 = 11002028;
const DOCTOR_ID: u32 = 11002018;
const RECEPTION_GUIDE_ID: u32 = 11001589;
const INN_DAY: u32 = 11001642;
const INN_NIGHT: u32 = 11001643;
const CAMP_DAY: u32 = 11001577;
const CAMP_NIGHT: u32 = 11001578;
const CAMP_SPY: u32 = 11001633;
/// Water Dragon Horn: one opens the weapon merchant's shop.
const WATER_DRAGON_HORN: u32 = 10076100;
const INN_COST: i64 = 500;

const CHAMPIONS: &str = "Battlefield Champions$R;are only 10 people in this world$R;who possess special abilities.$R;$PFor detailed information, please ask$R;the Tuner of War next to the bulletin$R;board in front of headquarters.$R;";
const RESISTANCE: &str = "We fight invaders$R;and continue the resistance movement$R;to retake \"Acropolis City\".$R;$PIf you're interested,$R;report to headquarters established$R;in \"Westfort Castle\".$R;$PFor Westfort Castle,$R;you take the flying garden from here,$R;cross the Aukrunia continent,$R;then cross the desert to arrive.$R;$PThe area around Westfort Castle$R;is relatively safe, but$R;dangerous monsters may appear on the way.$R;$PYou can take a detour, but$R;if you get caught up,$R;you can ride a \"riding pet\"$R;to keep moving.$R;";
const LITTLE_WARRIOR: &str =
    "Little warrior.$R;$RMay your noble soul$R;not be tainted by this world......$R;";
const RESEARCH_1: &str = "Hmm~$R;If we could analyze this algorithm,$R;we could probably bring several systems$R;under our control......$R;";
const RESEARCH_2: &str = "This is quite interesting.$R;$PIf this part is like this,$R;then substituting this formula here......$R;$PHmm, doesn't seem to work.$R;";
const RESEARCH_3: &str =
    "Ah! Wait a moment!$R;If you transform that formula like this$R;and apply this rule......$R;";
const RESEARCH_4: &str = "Oh, this is surprising.$R;You're quite skilled.$R;$PHowever, that means$R;this becomes a new problem.$R;";
const RESEARCH_END: &str = "......$R;$P(Better not disturb them)$R;";
const NO_GOLD: &str = "Insufficient gold$R;";
const RELIEVED: &str = "Did that relieve some of your fatigue?$R;";
const CAMP_SLEEP: &str =
    "Then please$R;find a comfortable spot to sleep$R;and rest~$R;$RWell then, good night.$R;";

/// Reads the day/night toggle of the Dominion tents.
fn night(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(Emojie00::Toggle))
}

fn set_night(ctx: &mut ScriptCtx, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Emojie00::Toggle, on))
}

/// Takes the inn fee when the PC holds it; false (nothing taken) otherwise.
fn pay_inn(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < INN_COST {
            return false;
        }
        pc.set_gold(pc.gold() - INN_COST);
        true
    })
}

// ---- Gunkan Island Underground (22197000) ----

/// Resistance Reception (11002037), Gunkan Island Underground (map 22197000): quest counter and talk about the
/// Resistance and the local monsters.
pub const GUNKAN_RECEPTION: EventDef = event_def(
    11002037,
    "Script.M22197000.S11002037",
    EventKind::Npc,
    gunkan_reception,
);

fn gunkan_reception(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = [
            "Quest counter",
            "Ask about Battlefield Champions",
            "Ask about the Resistance",
            "Recommended starting enemies?",
            "About the monsters deeper inside",
            "Nothing",
        ];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                ctx.say_t(131, LITTLE_WARRIOR, RECEPTION)?;
                ctx.handle_quest(61).await
            }
            2 => ctx.say_t(131, CHAMPIONS, RECEPTION),
            3 => ctx.say_t(131, RESISTANCE, RECEPTION),
            4 => ctx.say_npc_t(
                RECEPTION_GUIDE_ID,
                131,
                "LV1~: Maryus$R;LV5~: Piyopiyo$R;LV8~: Gorchin$R;LV13~: Musket Spinne$R;LV16~: Lunatic$R;",
                RECEPTION,
            ),
            5 => ctx.say_t(131, "In the underground waterways deeper inside,$R;monsters such as Dominion Toad,$R;Early Diner,$R;Mukade Diner$R;have been confirmed.$R;$RIf you have skill, this area$R;should be opponents you can defeat without much effort.$R;$PAs for what's beyond......$R;$P......I'm sorry.$R;$RInformation here is conflicting,$R;and I don't know any more details.$R;", RECEPTION),
            _ => Ok(()),
        }
    })
}

/// Resistance Researcher A (11002027), Gunkan Island Underground (map 22197000): talk with Researcher B.
pub const RESEARCHER_A_TALK: EventDef = event_def(
    RESEARCHER_A_ID,
    "Script.M22197000.S11002027",
    EventKind::Npc,
    researcher_a,
);

fn researcher_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, RESEARCH_1, RESEARCHER_A)?;
        ctx.say_npc_t(RESEARCHER_B_ID, 131, RESEARCH_2, RESEARCHER_B)?;
        ctx.say_t(131, RESEARCH_3, RESEARCHER_A)?;
        ctx.say_npc_t(RESEARCHER_B_ID, 131, RESEARCH_4, RESEARCHER_B)?;
        ctx.say_npc_t(0, 131, RESEARCH_END, " ")
    })
}

/// Resistance Researcher B (11002028), Gunkan Island Underground (map 22197000): talk with Researcher A.
pub const RESEARCHER_B_TALK: EventDef = event_def(
    RESEARCHER_B_ID,
    "Script.M22197000.S11002028",
    EventKind::Npc,
    researcher_b,
);

fn researcher_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(RESEARCHER_A_ID, 131, RESEARCH_1, RESEARCHER_A)?;
        ctx.say_t(131, RESEARCH_2, RESEARCHER_B)?;
        ctx.say_npc_t(RESEARCHER_A_ID, 131, RESEARCH_3, RESEARCHER_A)?;
        ctx.say_t(131, RESEARCH_4, RESEARCHER_B)?;
        ctx.say_npc_t(0, 131, RESEARCH_END, " ")
    })
}

/// Resistance Wounded Soldier (11002020), Gunkan Island Underground (map 22197000): talk with the doctor and nurse.
pub const WOUNDED_SOLDIER: EventDef = event_def(
    11002020,
    "Script.M22197000.S11002020",
    EventKind::Npc,
    wounded_soldier,
);

fn wounded_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(112, "Owowowowow.$R;", WOUNDED)?;
        ctx.say_npc_t(
            DOCTOR_ID,
            131,
            "Hahahahaha$R;Quite a worthwhile modification...... I mean$R;a lively patient worth treating$R;",
            DOCTOR,
        )?;
        ctx.say_t(112, "Eh?$R;", WOUNDED)?;
        ctx.say_npc_t(
            DOCTOR_ID,
            131,
            "What, I won't do anything bad.$R;Just a little research......$R;",
            DOCTOR,
        )?;
        ctx.say_t(
            112,
            "Ah, no, um, sorry!$R;This wound, it must have been my imagination!$R;",
            WOUNDED,
        )?;
        ctx.say_npc_t(
            11002019,
            131,
            "Doctor!$R;Please don't tease the young ones.$R;Don't you feel sorry for him!$R;",
            "Resistance Nurse",
        )?;
        ctx.say_npc_t(
            DOCTOR_ID,
            131,
            "Ah~, sorry sorry.$R;Teasing patients is my bad habit.$R;I'm self-proclaimed 'reliable in skill', so be at ease.$R;",
            DOCTOR,
        )?;
        ctx.say_t(112, "S, self-proclaimed!?$R;", WOUNDED)
    })
}

/// Vermelio (11002026), Gunkan Island Underground (map 22197000): talk.
pub const VERMELIO: EventDef = event_def(
    11002026,
    "Script.M22197000.S11002026",
    EventKind::Npc,
    vermelio,
);

fn vermelio(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Due to the failure of the advance assault unit,$R;the upper echelons have become cautious$R;about another assault, it seems.$R;$PI was underestimated......$R;", "Vermelio")
    })
}

/// Weapon Merchant (11002034), Gunkan Island Underground (map 22197000): opens shop 289 for one Water Dragon Horn.
pub const WEAPON_MERCHANT: EventDef = event_def(
    11002034,
    "Script.M22197000.S11002034",
    EventKind::Npc,
    weapon_merchant,
);

fn weapon_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(WATER_DRAGON_HORN)? > 0 {
            // security: the horn is taken before the shop opens, so dropping it while the shop is open does not
            // leave the shop free.
            ctx.take_item(WATER_DRAGON_HORN, 1)?;
            return ctx.open_shop_buy(289).await;
        }
        ctx.say_t(131, "......sigh, this is troublesome.$R;$PAiya!?$R;Me, not suspicious!$R;Still, preparing~!$R;", WEAPONS)?;
        ctx.say_t(131, "Ah, that's right, customer!$R;Do you know 'Water Dragon's Horn'?$R;Me, looking for it~$R;", WEAPONS)
    })
}

/// Zacco (11002024), Gunkan Island Underground (map 22197000): talk with Yowai.
pub const ZACCO: EventDef = event_def(
    11002024,
    "Script.M22197000.S11002024",
    EventKind::Npc,
    zacco,
);

fn zacco(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11002025,
            131,
            "Brother Zakko,$R;I can't accept some upstart kid$R;being our captain.$R;",
            "Yowai",
        )?;
        ctx.say_t(131, "Shut up, Yowai!$R;$P......But that smug face.$R;I thought I'd seen him somewhere,$R;and turns out he's the one who's been$R;showing off in Gokatsuyaku$R;the Crimson Thunder God.$R;$PWhether his rumored skill is fitting for our captain or not,$R;let's see his prowess in real combat.$R;", "Zakko")
    })
}

// ---- Underground Water Treatment Facility (22198000) ----

/// Billy Tarpa (11002240), Underground Water Treatment Facility (map 22198000): talk.
pub const BILLY_TARPA: EventDef = event_def(
    11002240,
    "Script.M11002240.S11002240",
    EventKind::Npc,
    billy_tarpa,
);

fn billy_tarpa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            65535,
            "Are you going to bully$R;Tarpa too? ......bully?$R;",
            "Billy Tarpa",
        )
    })
}

// ---- Rajomon Corridor (32003001) ----

/// Rajomon Gatekeeper (11001722), Rajomon Corridor (map 32003001): talk.
pub const RAJOMON_GATEKEEPER: EventDef = event_def(
    11001722,
    "Script.M32003001.S11001722",
    EventKind::Npc,
    rajomon_gatekeeper,
);

fn rajomon_gatekeeper(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Tch......enemies!?$R;$RHave they slipped$R;past our watch!?$R;",
            "Rashomon Gate Guard",
        )
    })
}

/// Siege Reception Badeler (11001720), Rajomon Corridor (map 32003001): talk.
pub const SIEGE_BADELER: EventDef = event_def(
    11001720,
    "Script.M32003001.S11001720",
    EventKind::Npc,
    siege_badeler,
);

fn siege_badeler(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Wa, waaaaah!!$R;Th, the enemy is attacking!?$R;$RS, somebody help~!$R;",
            "Battle Receptionist Glue",
        )
    })
}

/// Siege Reception Bauri (11001719), Rajomon Corridor (map 32003001): talk.
pub const SIEGE_BAURI: EventDef = event_def(
    11001719,
    "Script.M32003001.S11001719",
    EventKind::Npc,
    siege_bauri,
);

fn siege_bauri(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "An, an enemy attack!?$R;Where on earth from......$R;",
            "Battle Receptionist Bauli",
        )
    })
}

/// Siege Reception Eckert (11001721), Rajomon Corridor (map 32003001): talk.
pub const SIEGE_ECKERT: EventDef = event_def(
    11001721,
    "Script.M32003001.S11001721",
    EventKind::Npc,
    siege_eckert,
);

fn siege_eckert(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "It's dangerous here!$R;Hurry up and evacuate!!$R;",
            "Battle Receptionist Eckert",
        )
    })
}

/// Supplier Doga (11001698), Rajomon Corridor (map 32003001): general goods, CP reward and bargain shops.
pub const SUPPLIER_DOGA: EventDef = event_def(
    11001698,
    "Script.M32003001.S11001698",
    EventKind::Npc,
    supplier_doga,
);

fn supplier_doga(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Oh my! What a cute one~ ?$R;$RI'm Doga the Supplier.$R;Call me Doga-chan~ ?$R;$R......Hey?$R;Don't you think peace is boring?$R;Isn't there something fun$R;to shake my \"heart\"......?$R;", DOGA)?;
        let opts = [
            "Stop",
            "General goods",
            "CP reward items",
            "Bargain finds",
            "Want to sell",
            "Chat",
        ];
        match ctx
            .select("Want to take a look at something?", "", &opts)
            .await?
        {
            2 => {
                ctx.say_t(131, "Sure thing~ ?$R;Take your time looking~ ?$R;", DOGA)?;
                ctx.open_shop_buy(286).await?;
                ctx.say_t(131, "Come again~ ?$R;", DOGA)
            }
            3 => {
                ctx.say_t(131, "These require \"CP\",$R;so be careful~ ?$R;", DOGA)?;
                ctx.open_shop_buy(350).await?;
                ctx.say_t(131, "Come visit me again~ ?$R;", DOGA)
            }
            4 => {
                ctx.say_t(131, "Oh? You want to see bargain finds?$R;$RHmm......, the things here are$R;all impractical items$R;you don't even know what to use them for......$R;$RIf you really want them from the bottom of your h-e-a-r-t,$R;I'll let you have them......$R;", DOGA)?;
                ctx.open_shop_buy(351).await?;
                ctx.say_t(131, "Why are they so expensive......?$R;$R......Actually, I got scammed.$R;$RThey sold me these incomprehensible things$R;at outrageous prices......$R;$R......Absolutely......unforgivable......$R;$PThat bastard, when I find him,$R;I'll rip out his guts!!$R;And feed them to the Skinks!!$R;", DOGA)
            }
            _ => Ok(()),
        }
    })
}

/// WF Defense Chief (11001718), Rajomon Corridor (map 32003001): asks the PC to check on the young master and warps
/// to map 32003000 on acceptance.
pub const WF_DEFENSE_CHIEF: EventDef = event_def(
    11001718,
    "Script.M32003001.S11001718",
    EventKind::Npc,
    wf_defense_chief,
);

fn wf_defense_chief(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(131, "What was that, that explosion just now......$R;$RHmm? It's dangerous here!$R;Get out of here right now......$R;$RWhat's that? You're looking for the young master?$R;$PThe young master is deeper inside,$R;but something seems off......$R;$RI'd like to go check on him,$R;but right now I can't leave this post.$R;$R......I'm sorry, but$R;could you go check on the young master?$R;", "WF Defense Chief")?;
        if ctx
            .select("What to do?", "", &["Decline", "Accept the request"])
            .await?
            == 2
        {
            ctx.warp(32003000, 7, 38)?;
        }
        Ok(())
    })
}

// ---- Refugee Tent (32200000) ----

/// Inn (11001642), Refugee Tent (map 32200000): a night's rest for 500 gold, or sleep until night (sets the night
/// toggle and swaps to the night innkeeper).
pub const REFUGEE_INN_DAY: EventDef = event_def(
    INN_DAY,
    "Script.M32200000.S11001642",
    EventKind::Npc,
    refugee_inn_day,
);

fn refugee_inn_day(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(209, "Welcome~!$R;$ROne night costs 500 gold$R;and can fully restore the customer's body and mind!$R;$RIf you need anything like medicine,$R;I can give it to you~!$R;", INN)?;
        let opts = [
            "No thanks",
            "Stay one night",
            "Rest until night",
            "Want to use the shop",
        ];
        match ctx.select("One night costs 500 gold~!", "", &opts).await? {
            2 => {
                if !pay_inn(ctx)? {
                    return ctx.say(131, NO_GOLD);
                }
                ctx.play_sound(4001, false, 100, 50)?;
                ctx.fade(1, 0)?;
                ctx.wait(10000)?;
                ctx.fade(0, 0)?;
                ctx.heal()?;
                ctx.wait(1000)?;
                ctx.say(131, RELIEVED)
            }
            3 => {
                ctx.say_t(
                    209,
                    "I'll wake you when night comes.$R;$RGet a good sleep~$R;",
                    INN,
                )?;
                ctx.fade(1, 0)?;
                ctx.wait(8250)?;
                ctx.wait(990)?;
                ctx.play_sound(4001, false, 100, 50)?;
                ctx.npc_show(INN_NIGHT, 0)?;
                ctx.npc_hide(INN_DAY)?;
                set_night(ctx, true)?;
                ctx.fade(0, 0)
            }
            _ => Ok(()),
        }
    })
}

/// Inn (11001643), Refugee Tent (map 32200000): the night innkeeper; a night's rest for 500 gold clears the night
/// toggle and swaps back to the day innkeeper.
pub const REFUGEE_INN_NIGHT: EventDef = event_def(
    INN_NIGHT,
    "Script.M32200000.S11001643",
    EventKind::Npc,
    refugee_inn_night,
);

fn refugee_inn_night(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(136, "......(snoring loudly)$R;$P......Oh, a customer......?$R;$RIf you want to rest, just$R;find a spot over there......$R;$PBut I'll still collect the lodging fee......$R;", INN)?;
        let opts = ["No thanks", "Stay one night", "Want to use items"];
        if ctx.select("One night costs 500 gold.", "", &opts).await? != 2 {
            return Ok(());
        }
        if !pay_inn(ctx)? {
            return ctx.say(131, NO_GOLD);
        }
        ctx.play_sound(4001, false, 100, 50)?;
        ctx.fade(1, 0)?;
        ctx.wait(10000)?;
        ctx.heal()?;
        ctx.wait(1000)?;
        ctx.npc_show(INN_DAY, 0)?;
        ctx.npc_hide(INN_NIGHT)?;
        ctx.fade(0, 0)?;
        ctx.say(131, RELIEVED)?;
        set_night(ctx, false)
    })
}

/// Resistance Reception (11001640), Refugee Tent (map 32200000): talk about the Resistance and the local monsters.
pub const REFUGEE_RECEPTION: EventDef = event_def(
    11001640,
    "Script.M32200000.S11001640",
    EventKind::Npc,
    refugee_reception,
);

fn refugee_reception(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = [
            "Quest counter",
            "Ask about Battlefield Champions",
            "Ask about the Resistance",
            "Recommended starting enemies?",
            "About surrounding monsters",
            "Nothing",
        ];
        match ctx.select("What do you want to do?", "", &opts).await? {
            2 => ctx.say_t(131, CHAMPIONS, RECEPTION),
            3 => ctx.say_t(131, RESISTANCE, RECEPTION),
            4 => ctx.say_npc_t(
                RECEPTION_GUIDE_ID,
                131,
                "LV1~: Marsus$R;LV5~: Piyopiyo$R;LV8~: Gorchin$R;LV13~: Musket Spinne$R;LV16~: Lunatic$R;",
                RECEPTION,
            ),
            5 => ctx.say_npc_t(RECEPTION_GUIDE_ID, 131, "On Battleship Island, Marsus, Piyopiyo,$R;Gorchin, Musket Spinne,$R;Lunatic and other creatures live there.$R;$PSimilar creatures also live$R;around Westfort, so you can$R;go hunt over there.$R;$PAt night, Doku Marsus,$R;Musket Spinne,$R;Flame Gorchin,$R;Sprite, Salamander$R;and other monsters appear.$R;$PFlame Gorchin, Sprite,$R;Salamander are strong,$R;so low-level people like me$R;should not engage them.$R;", RECEPTION),
            6 => ctx.say_t(131, LITTLE_WARRIOR, RECEPTION),
            _ => Ok(()),
        }
    })
}

/// Teleport Point (10001629), Refugee Tent (map 32200000): back to Battleship Island, night (12035001) or day
/// (12035000) by the night toggle.
pub const REFUGEE_TELEPORT: EventDef = event_def(
    10001629,
    "Script.M32200000.S10001629",
    EventKind::Npc,
    refugee_teleport,
);

fn refugee_teleport(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if night(ctx)? {
            ctx.warp(12035001, 46, 176)
        } else {
            ctx.warp(12035000, 46, 176)
        }
    })
}

// ---- Camp Tent (32200001) ----

/// Camp Inn (11001577), Camp Tent (map 32200001): free rest that sets the night toggle and swaps to the night
/// keeper, or the shop.
pub const CAMP_INN_DAY: EventDef = event_def(
    CAMP_DAY,
    "Script.M32200001.S11001577",
    EventKind::Npc,
    camp_inn_day,
);

fn camp_inn_day(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(135, "Welcome!$R;Want some medicine~?$R;$RAlso, so everyone can rest in this tent$R;anytime, we're always open$R;", CAMP)?;
        match ctx
            .select("Want to rest?", "", &["No", "Yes", "Want to use the shop"])
            .await?
        {
            2 => {
                ctx.say_npc_t(CAMP_NIGHT, 136, CAMP_SLEEP, CAMP)?;
                ctx.play_sound(4001, false, 100, 50)?;
                ctx.fade(1, 0)?;
                ctx.wait(10000)?;
                ctx.heal()?;
                ctx.wait(1000)?;
                ctx.npc_show(CAMP_NIGHT, 0)?;
                ctx.npc_hide(CAMP_DAY)?;
                ctx.fade(0, 0)?;
                set_night(ctx, true)
            }
            3 => ctx.open_shop_buy(245).await,
            _ => Ok(()),
        }
    })
}

/// Camp Inn (11001578), Camp Tent (map 32200001): the night keeper; resting clears the night toggle and swaps back
/// to the day keeper.
pub const CAMP_INN_NIGHT: EventDef = event_def(
    CAMP_NIGHT,
    "Script.M32200001.S11001578",
    EventKind::Npc,
    camp_inn_night,
);

fn camp_inn_night(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(136, "Yawn......$R;$R......Welcome.$R;A customer......?$R;$PIf you're tired,$R;you can rest here~......$R;$R......When morning comes$R;I'll wake you up~......$R;", CAMP)?;
        if ctx
            .select("Want to rest?", "", &["No", "Yes", "Want to use the shop"])
            .await?
            != 2
        {
            return Ok(());
        }
        ctx.say_npc_t(CAMP_NIGHT, 136, CAMP_SLEEP, CAMP)?;
        ctx.fade(1, 0)?;
        ctx.wait(8250)?;
        ctx.wait(990)?;
        ctx.play_sound(4001, false, 100, 50)?;
        ctx.npc_show(CAMP_DAY, 0)?;
        ctx.npc_hide(CAMP_NIGHT)?;
        set_night(ctx, false)?;
        ctx.fade(0, 0)
    })
}

/// Resistance Intelligence Agent (11001633), Camp Tent (map 32200001): warns about the West Akronia Plains.
pub const CAMP_INTEL_AGENT: EventDef = event_def(
    CAMP_SPY,
    "Script.M32200001.S11001633",
    EventKind::Npc,
    camp_spy,
);

fn camp_spy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_npc_t(
            CAMP_DAY,
            135,
            "Ah, ah......$R;Don't wake him......$R;",
            CAMP,
        )?;
        ctx.say_t(136, "......It's all right, miss.$R;", SPY)?;
        ctx.say_t(
            136,
            "......Miss, never approach$R;the West Akronia Plains$R;to the east of here.$R;$RThat place is dangerous.$R;",
            SPY,
        )
    })
}

// ---- Helsvark (Night) (50062000) ----

/// Way Back (10001645), Helsvark (Night) (map 50062000): warns that leaving restarts the event, then warps to
/// Helsvark (map 12020001) on confirmation.
pub const HELSVARK_WAY_BACK: EventDef = event_def(
    10001645,
    "Script.M50062000.S10001645",
    EventKind::Npc,
    helsvark_way_back,
);

fn helsvark_way_back(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "……$R;류석으로 도망가는것은$R위험한 느낌이 든다$R;",
            "",
        )?;
        ctx.say_npc_t(0, 0, "원래의 맵으로 돌아가면$R;이벤트를 처음부터$R다시 시작해야 합니다$R;상관 없으십니까?$R;", "주의!")?;
        if ctx
            .select("어떻게 할까?", "", &["돌아간다", "돌아 가지 않는다"])
            .await?
            == 1
        {
            ctx.warp(12020001, 51, 95)?;
        }
        Ok(())
    })
}

// ---- Dominion teleport points ----

/// Teleport point (10001646): into the Camp Tent (map 32200001), showing the night keeper or the day staff by the
/// night toggle.
pub const TELEPORT_CAMP_TENT: EventDef = event_def(
    10001646,
    "Script.P10001646",
    EventKind::Npc,
    teleport_camp_tent,
);

fn teleport_camp_tent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if night(ctx)? {
            ctx.npc_show(CAMP_NIGHT, 0)?;
            ctx.npc_hide(CAMP_SPY)?;
            ctx.npc_hide(CAMP_DAY)?;
        } else {
            ctx.npc_hide(CAMP_NIGHT)?;
            ctx.npc_show(CAMP_SPY, 0)?;
            ctx.npc_show(CAMP_DAY, 0)?;
        }
        ctx.warp(32200001, 2, 5)
    })
}

/// Teleport point (10001620): to Helsvark, night (map 12020001) or day (map 12020000) by the night toggle.
pub const TELEPORT_HELSVARK_WEST: EventDef = event_def(
    10001620,
    "Script.P10001620",
    EventKind::Npc,
    teleport_helsvark_west,
);

fn teleport_helsvark_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if night(ctx)? {
            ctx.warp(12020001, 108, 77)
        } else {
            ctx.warp(12020000, 110, 75)
        }
    })
}

/// Teleport point (10001638): to map 22004002.
pub const TELEPORT_22004002: EventDef = event_def(
    10001638,
    "Script.P10001638",
    EventKind::Npc,
    teleport_22004002,
);

fn teleport_22004002(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(22004002, 105, 101) })
}

/// Teleport point (10001639): to Helsvark, night (map 12020001) or day (map 12020000) by the night toggle.
pub const TELEPORT_HELSVARK_EAST: EventDef = event_def(
    10001639,
    "Script.P10001639",
    EventKind::Npc,
    teleport_helsvark_east,
);

fn teleport_helsvark_east(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if night(ctx)? {
            ctx.warp(12020001, 182, 49)
        } else {
            ctx.warp(12020000, 184, 49)
        }
    })
}

/// Teleport point (10001766): to the Underground Water Treatment Facility (map 22198000).
pub const TELEPORT_WATER_FACILITY: EventDef = event_def(
    10001766,
    "Script.P10001766",
    EventKind::Npc,
    teleport_water_facility,
);

fn teleport_water_facility(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(22198000, 97, 127) })
}

/// Teleport point (10001765): to Gunkan Island Underground (map 22197000).
pub const TELEPORT_GUNKAN_UNDERGROUND: EventDef = event_def(
    10001765,
    "Script.P10001765",
    EventKind::Npc,
    teleport_gunkan_underground,
);

fn teleport_gunkan_underground(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(22197000, 32, 16) })
}

pub static EVENTS: &[EventDef] = &[
    GUNKAN_RECEPTION,
    RESEARCHER_A_TALK,
    RESEARCHER_B_TALK,
    WOUNDED_SOLDIER,
    VERMELIO,
    WEAPON_MERCHANT,
    ZACCO,
    BILLY_TARPA,
    RAJOMON_GATEKEEPER,
    SIEGE_BADELER,
    SIEGE_BAURI,
    SIEGE_ECKERT,
    SUPPLIER_DOGA,
    WF_DEFENSE_CHIEF,
    REFUGEE_INN_DAY,
    REFUGEE_INN_NIGHT,
    REFUGEE_RECEPTION,
    REFUGEE_TELEPORT,
    CAMP_INN_DAY,
    CAMP_INN_NIGHT,
    CAMP_INTEL_AGENT,
    HELSVARK_WAY_BACK,
    TELEPORT_CAMP_TENT,
    TELEPORT_HELSVARK_WEST,
    TELEPORT_22004002,
    TELEPORT_HELSVARK_EAST,
    TELEPORT_WATER_FACILITY,
    TELEPORT_GUNKAN_UNDERGROUND,
];
