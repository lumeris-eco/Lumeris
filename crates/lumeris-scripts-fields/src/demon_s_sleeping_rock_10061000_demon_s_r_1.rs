//! Field NPCs of Demon's Rock Bed, Istoh Cape, the Primordial Forest, the Northern Edge of Eternity and its igloos,
//! the Frozen Mine, the Granary Region and the Iron Volcano.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Crystal, DFHJFlags, Job2X_06, Job2X_12, Neko_03, Neko_06, OnigiriKadoQuest, YGLFlags};

// ---- Demon's Rock Bed (10061000) ----------------------------------------------------------------------------------

/// Heir (11000551), Demon's Rock Bed (map 10061000): complains about the heat.
pub const HEIR: EventDef = event_def(11000551, "Script.M10061000.S11000551", EventKind::Npc, heir);

fn heir(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "I hate the cold, that's why I came from Norsen,$R;$Rbut why is it so hot here?$R;$PWhere on earth$R;is a place fit to live?$R;")
    })
}

/// The character mask key of the Onigiri Kado reward flags.
const GHOST_SLASH_FLAGS: &str = "GhostSlashQuestFlag";
/// The character variable counting the Onigiri Kado errands.
const GHOST_SLASH_COUNTER: &str = "GhostSlashQuestCounter";
const GADU: u32 = 11000382;
const GADU_GIFT: u32 = 10000201;
const GADU_STORY: &str = "What?$R;Wahahahaha, you're joking, right!?$R;If you're asking me whether$R I've ever done that sort of thing,$R even if I said no, you wouldn't believe me$R;What girl would want to marry a guy like me?$R;$PRight now I'm more worried about$R Marsha, who was taken by the Mixed Knights$R;$PBack when I was young and foolish,$R I owed her mother a favor.$R;$RI can't just stand by and watch!$R;$PAlright! I'll save Marsha!$R;$PAs for the children taken by the Knights......$R;$RGo ask the Riddle Uncle for help.$R;$RIf you mention my name,$R he'll tell you about the secret passage$R underneath the guild palace.$R;$PHe knows the alleys of Acropolis very well$R;";

/// Onigiri Kado (11000382), Demon's Rock Bed (map 10061000): Nekomata story steps, errand rewards and his shop.
pub const ONIGIRI_KADO: EventDef = EventDef {
    texts: QuestTexts {
        transport_dest: "Oh oh oh, you're here? Just in time.",
        transport_complete_dest: "Oh~. Thanks a lot for the goods, go grab your reward.",
        got_transport_quest: "Hurry and bring me what I asked for!",
        ..QuestTexts::DEFAULT
    },
    ..event_def(GADU, "Script.M10061000.S11000382", EventKind::Npc, onigiri_kado)
};

fn onigiri_kado(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (sumire_heart, sumire_quest, counter) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_06::AnzuQuestStarted)
                    && !pc.a_mask.test_flag(Neko_06::GotAnzu)
                    && pc.a_mask.test_flag(Neko_03::SumirekoQuestDone)
                    && pc.c_mask.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !pc.c_mask.test_flag(Neko_06::GotSumirekoShard),
                pc.a_mask.test_flag(Neko_03::SumirekoQuestStarted)
                    && !pc.a_mask.test_flag(Neko_03::SumirekoQuestDone)
                    && pc.c_mask.test_flag(Neko_03::TalkedToMomokoOnAirship)
                    && !pc.c_mask.test_flag(Neko_03::TalkedToPotaka),
                pc.c_int[GHOST_SLASH_COUNTER],
            )
        })?;

        if sumire_heart {
            ctx.wait(990)?;
            ctx.show_effect_at(137, 32, 5058)?;
            ctx.wait(990)?;
            ctx.show_effect_at(137, 32, 5179)?;
            ctx.wait(1980)?;
            ctx.say_npc_t(0, 131, "(......Ah$R;$RSomehow there's a familiar presence...?$R;$RThis presence is......... Sumire!)$R;", " ")?;
            ctx.say_npc_t(0, 131, "Aaah, what a cool old man!$R;$RSomeday I'll$R become a cool guy like that too!$R;$P...Hey, hey$R;KOU$R;$RIs the kid Riro here?$R;", "Nekomata (Anzu)")?;
            ctx.say_t(131, "Wha-, what is it, what's going on?$R;$RRiro is indeed$R taking a nap in the back hut...$R;", "Ghost Slayer Gadu")?;
            ctx.say_npc_t(0, 131, "Nyaaaaa~~~!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            ctx.say_npc_t(0, 131, "You recovered the heart of$R 'Burdened Demon - Nekomata (Sumire)'!$R;", " ")?;
            ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
            ctx.say_npc_t(0, 131, "Why, Anzu!?$R;$R...How did I end up here...?$R;", "Nekomata (Sumire)")?;
            ctx.say_npc_t(0, 131, "(Phew...$RIt really was here... thank goodness.)$R;", " ")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotSumirekoShard, true));
        }

        if sumire_quest {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::TalkedToPotaka, true))?;
            ctx.say_npc(GADU, 131, "$RYou look pale,$R is something the matter?$R;")?;
            ctx.say_npc(0, 131, "Tell Gadu what happened$R;")?;
            return ctx.say_npc(GADU, 131, GADU_STORY);
        }

        if counter == 0 {
            return ctx.say(131, "I'm Gadu the ghost slayer.$R;A somewhat famous adventurer$R;I was planning to go on a journey$R;and ended up in Iron Saus$R;but it's just too hot here.$R;");
        }
        if counter == 1 {
            let got_first =
                ctx.pc_mut(|pc| pc.c_mask.test(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotFirstReward as i32))?;
            if !got_first {
                if ctx.check_inventory(GADU_GIFT, 1)? {
                    ctx.say(131, "Heh heh, thanks for handling that errand last time,$R;I really appreciate it.$R;$RHere's a little token of thanks$R;")?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_value(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotFirstReward as i32, true)
                    })?;
                    let name = gd().items.items.get(GADU_GIFT).map_or("", |d| d.name.as_str());
                    ctx.say(131, &format!("Received one [{name}]$R;"))?;
                    // gift: errand reward, once per character, guarded by `GotFirstReward` set just before
                    ctx.give_item(GADU_GIFT, 1, 0, 0)?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    ctx.say(131, "Just a small gesture, no need to be polite$R;$RShould make a nice weapon$R;")?;
                } else {
                    ctx.say(131, "$PYou're carrying too much,$R;$Rsort out your luggage first$R;and then come back$R;")?;
                }
            }
            let got_points =
                ctx.pc_mut(|pc| pc.c_mask.test(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotSkillPointReward as i32))?;
            if !got_points {
                ctx.skill_point_bonus(0, 1)?;
                ctx.wait(2000)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(1000)?;
                ctx.say(131, "Skill points increased by 1$R;")?;
                ctx.say(131, "Just a small gesture,$R;no need to be polite$R;")?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_value(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotSkillPointReward as i32, true)
                })?;
            }
            let both = ctx.pc_mut(|pc| {
                pc.c_mask.test(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotFirstReward as i32)
                    && pc.c_mask.test(GHOST_SLASH_FLAGS, OnigiriKadoQuest::GotSkillPointReward as i32)
            })?;
            if both {
                return ctx.say(131, "Even though you brought me some good things,$R;it's still so hot here.....$R;Could you bring me some more?$R;Don't worry, I won't shortchange you!$R;");
            }
        }
        if counter >= 2 {
            ctx.say(131, "Thanks so much for helping out so many times.$R;Now let me show you my prized gear!$R;")?;
            ctx.open_shop_buy(112).await?;
        }
        Ok(())
    })
}

/// Party Recruitment Plaza (12002053), Demon's Rock Bed (map 10061000): sign.
pub const PARTY_RECRUITMENT_PLAZA: EventDef =
    event_def(12002053, "Script.M10061000.S12002053", EventKind::Npc, party_recruitment_plaza);

fn party_recruitment_plaza(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This place is where warriors$R recruit party members$R;$RForm a tight-knit team......$R;$R          'Iron Saus Federation'$R;")
    })
}

// ---- Istoh Cape (10018000) ----------------------------------------------------------------------------------------

/// The character mask key of the Eastern Cape flags.
const DFHJ: &str = "DFHJ";
const EARTH_CRYSTAL_ITEM: u32 = 10014300;
const EMERALD: u32 = 60091051;
const HUNTER_BOW: u32 = 10012400;
const HUNTER_BOW_EARTH: u32 = 60091054;
const EARTH_STONE: u32 = 10011205;
const WOODEN_ARROW: u32 = 10026400;
const EARTH_ARROW: u32 = 10026505;
const MISUNDERSTOOD: &str = "Oh dear… I misunderstood$R;";

/// Earth Spirit (11000109), Istoh Cape (map 10018000): crystal and job-change prayers, earth infusion of bows and
/// arrows.
pub const EARTH_SPIRIT: EventDef = event_def(11000109, "Script.M10018000.S11000109", EventKind::Npc, earth_spirit);

fn earth_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (collecting, other_spirit) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Crystal::StartedCollecting) && !m.test_flag(Crystal::MetEarthSpirit),
                m.test_flag(Crystal::MetLightSpirit)
                    || m.test_flag(Crystal::MetDarkSpirit)
                    || m.test_flag(Crystal::MetFireSpirit)
                    || m.test_flag(Crystal::MetWaterSpirit)
                    || m.test_flag(Crystal::MetWindSpirit),
            )
        })?;
        if collecting && ctx.count_item(EARTH_CRYSTAL_ITEM)? >= 1 {
            if !other_spirit {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Crystal::MetEarthSpirit, true))?;
                ctx.say(131, "Hello!$R;$RMy name is Nibu! I'm the Earth Spirit$R;$RWhat is it?$R;$P…$R;$RWhat? Infuse power into the 'Crystal'?$R;$RWhat's the meaning of doing that?$R;Although I don't know either, it seems quite fun$R;Then I'll help you$R;$PReady? Let's begin~$R;")?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4035)?;
                return ctx.say(131, "Power has been infused into the 'Crystal'$R;…?$R;Looks like more power$R;can no longer be added$R;");
            }
            return ctx.say(131, "Hello!$R;$RMy name is Nibu! I'm the Earth Spirit$R;$RWhat is it?$R;$P…$R;$RWhat? Infuse power into the 'Crystal'?$R;$R…?$R;It seems other spirits' power is already in it$R;$PI can't infuse my power$R;into it anymore$R;");
        }

        let first_talk = !ctx.pc_mut(|pc| pc.c_mask.test(DFHJ, DFHJFlags::EarthSpiritFirstTalk as i32))?;
        if first_talk {
            ctx.say(131, "Hello$R;$RMy name is Nibu! I'm the Earth Spirit$R;$RWhat is it?$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_value(DFHJ, DFHJFlags::EarthSpiritFirstTalk as i32, true))?;
        } else {
            ctx.say(131, "Hello$R;What brings you to me?$R;")?;
        }

        let (prayed, started) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Job2X_06::PrayedEarthSpirit), pc.c_mask.test_flag(Job2X_06::JobChangeStarted))
        })?;
        if prayed {
            return ctx.say(131, "Keep it up!$R;");
        }
        if started {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::PrayedEarthSpirit, true))?;
            ctx.say(131, "Wow~ amazing$R;I didn't think anyone still does this kind of thing…$R;$PSince you've come this far, no reason not to do it, right?$R;$PWishing for the protection of the earth?$R;")?;
            return ctx.show_effect(4035);
        }

        if ctx.count_item(EMERALD)? >= 1 && ctx.count_item(HUNTER_BOW)? >= 1 {
            ctx.say(131, "Ah! That's an 'Emerald'$R;$RAh… in exchange for the emerald$R;you want me to infuse earth power$R;into the 'Hunter Battle Bow'?$R;")?;
            match ctx.select("What to do?", "", &["Request earth power infusion", "Give up"]).await? {
                1 => {
                    if ctx.check_inventory(HUNTER_BOW_EARTH, 1)? {
                        ctx.play_sound(3068, false, 100, 50)?;
                        ctx.wait(2000)?;
                        // security: the emerald and the bow are taken and the earth bow given in one step after
                        // the menu; without them nothing changes.
                        if !ctx.exchange(&[(EMERALD, 1), (HUNTER_BOW, 1)], &[(HUNTER_BOW_EARTH, 1)])? {
                            return Ok(());
                        }
                        ctx.say(131, "Got 'Hunter Battle Bow (Earth)'$R;")?;
                        return ctx.say(131, "Thanks for the 'Emerald'!$R;Please come again!$R;");
                    }
                    ctx.say(131, "Your luggage is too full, I can't give it to you$R;I don't like people who don't organize!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
            return Ok(());
        }
        if ctx.count_item(EARTH_STONE)? >= 1 && ctx.count_item(WOODEN_ARROW)? >= 1 {
            ctx.say(131, "Hey! This is the 'Earth Summoning Stone'$R;$RAh! So you want to use the summoning stone$R;to infuse earth power into 'Wooden Arrows'$R;is that right?$R;")?;
            match ctx.select("What to do?", "", &["Infuse earth power", "Give up"]).await? {
                1 => {
                    ctx.play_sound(3068, false, 100, 50)?;
                    ctx.wait(2000)?;
                    let arrows = ctx.count_item(WOODEN_ARROW)?;
                    if arrows > 200 {
                        if ctx.check_inventory(EARTH_ARROW, 200)? {
                            // security: stone and arrows are taken and the earth arrows given in one step after the
                            // menu; without them nothing changes.
                            if !ctx.exchange(&[(EARTH_STONE, 1), (WOODEN_ARROW, 200)], &[(EARTH_ARROW, 200)])? {
                                return Ok(());
                            }
                            ctx.say(131, "'Wooden Arrows' have become 'Earth Arrows'!$R;")?;
                            return ctx.say(131, "Ah… so tired$R;$RShall we stop here today?$R;If you want to do more$R;bring the Earth Summoning Stone!$R;");
                        }
                        return ctx.say(131, "Your luggage is too full, I can't give it to you$R;I really hate people who don't organize!$R;");
                    }
                    // security: arrows dropped during the menu leave nothing to infuse.
                    if arrows <= 0 {
                        return Ok(());
                    }
                    let n = arrows as u16;
                    ctx.say(131, "'Wooden Arrows' have become 'Earth Arrows'!$R;")?;
                    // security: stone and arrows are taken and the earth arrows given in one step; a full bag or a
                    // missing stone changes nothing.
                    if !ctx.exchange(&[(EARTH_STONE, 1), (WOODEN_ARROW, n)], &[(EARTH_ARROW, n)])? {
                        return Ok(());
                    }
                    ctx.say(131, "Giving me the 'Earth Summoning Stone'$RThank you so much$R;Come again next time!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// Kuntas (11000093), Istoh Cape (map 10018000): small talk.
pub const KUNTAS: EventDef = event_def(11000093, "Script.M10018000.S11000093", EventKind::Npc, kuntas);

fn kuntas(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.random(1, 2)? {
            1 => ctx.say(131, "We're almost at Faist$R;Although it looks peaceful on the outside$R;if you're not careful, accidents can happen$R;"),
            2 => ctx.say(131, "How's Acropolis lately?$R;If I keep staying here$R;I'll feel like I've become an orphan$R;"),
            _ => Ok(()),
        }
    })
}

/// Signpost (12002013), Istoh Cape (map 10018000): directions and a tip on the back.
pub const ISTOH_SIGNPOST: EventDef = event_def(12002013, "Script.M10018000.S12002013", EventKind::Npc, istoh_signpost);

fn istoh_signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "East: Faist Drawbridge$R;South: Earth Spirit$R;")?;
        if ctx.select("What's written on the back…", "", &["Take a look!", "Don't look!"]).await? == 1 {
            ctx.say(131, "Summer recommendation!$R;$RAdd sugar to 'Mineral Water'$R;and it becomes everyone's favorite 'Soda Water'$R;")?;
        }
        Ok(())
    })
}

// ---- Primordial Forest (20092000) ---------------------------------------------------------------------------------

const JADE_SPIRIT: u32 = 10034850;
const JADE: u32 = 10013002;
const PUPPET_SPIRIT: u32 = 10013000;

/// Nim Chief (11000743), Primordial Forest (map 20092000): puts a spirit into the 'Jade'.
pub const NIM_CHIEF: EventDef = event_def(11000743, "Script.M20092000.S11000743", EventKind::Npc, nim_chief);

fn nim_chief(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(JADE_SPIRIT)? >= 1 && ctx.count_item(JADE)? >= 1 && ctx.check_inventory(PUPPET_SPIRIT, 1)? {
            if ctx.select("What to do?", "             ", &["Give him 'Jade' and", "Do nothing"]).await? == 1 {
                // security: the spirit and the jade are taken and the puppet spirit given in one step after the
                // menu; without them nothing changes.
                if !ctx.exchange(&[(JADE_SPIRIT, 1), (JADE, 1)], &[(PUPPET_SPIRIT, 1)])? {
                    return Ok(());
                }
                ctx.say(131, "My child… open your eyes$R;It's time to go on a journey!$R;$RGo with him!$R;")?;
                ctx.show_effect(5018)?;
                ctx.wait(6000)?;
                ctx.say(131, "This child is a Wind God Spirit$R;He'll surely be of help to you$R;$RFarewell! My dear child…$R;")?;
                ctx.play_sound(2040, false, 100, 50)?;
                ctx.say(131, "Received 'Animated Puppet Spirit'!$R;")?;
            }
            return Ok(());
        }
        if ctx.count_item(JADE)? >= 1 {
            ctx.say(131, "Hah……hah…$R;$RAhh… now I can finally catch my breath$R;You have 'Jade'!$R;$PI am, from long ago, the chief of the spirit tribe$R;that built this prosperous forest!$R;$RPlease listen to my words.$R;")?;
            if ctx.select("What to do?", "", &["Listen", "Don't listen"]).await? == 1 {
                ctx.say(131, "As you can see, this forest$R;is gradually withering due to the poisonous mist$R;$RWhen the past civilization perished$R;someone unknown spread poisonous gas$R;$PFor spirits, the forest is as important as air$R;We can't breathe outside the forest$R;so we can't leave this place$R;$RThe destruction of this forest…$R;is the time of destruction for us spirits$R;$PThere's only one way to save us!$R;$PThat way is your 'Jade'$R;$RIt's a stone filled with the forest's power$R;With this stone$R;we can breathe anywhere$R;and we'll be able to survive$R;$PI beg you, put us inside that 'Jade'$R;and save us from this forest$R;$PMy companions, to avoid the poisonous gas$R;have turned into cocoons and are sleeping$R;$RPlease find the spirits$R;and bring 'Jade' to me, would you…$R;")?;
            }
            return Ok(());
        }
        ctx.say(131, "Cough… coough…$R;The poisonous gas in the forest is too thick, I can't breathe…$R;$RPlease give me 'Jade'…$R;")
    })
}

/// Stranded Adventurer (11000779), Primordial Forest (map 20092000): small talk.
pub const STRANDED_ADVENTURER: EventDef =
    event_def(11000779, "Script.M20092000.S11000779", EventKind::Npc, stranded_adventurer);

fn stranded_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.random(1, 2)? {
            1 => ctx.say(131, "Whoosh whoosh whoosh…$R;$ROn the way here, I heard screams!$R;$RWhat on earth happened?$R;"),
            2 => ctx.say(131, "Whoosh whoosh whoosh…$R;$RThe monsters are too strong, I can't go back!$R;So I'm waiting for other party members to come pick me up!$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Northern Edge of Eternity (10051000) -------------------------------------------------------------------------

const SILENT: &str = "...$R;";
const DANGEROUS: &str = "Dangerous...$RYou can't go any further$R;";

/// Norton Kingdom Resident (11000202), Northern Edge of Eternity (map 10051000): silent.
pub const NORTON_RESIDENT_1: EventDef = event_def(11000202, "Script.M10051000.S11000202", EventKind::Npc, silent);
/// Norton Kingdom Resident (11000203), Northern Edge of Eternity (map 10051000): warns of danger ahead.
pub const NORTON_RESIDENT_2: EventDef = event_def(11000203, "Script.M10051000.S11000203", EventKind::Npc, dangerous);
/// Norton Kingdom Resident (11000204), Northern Edge of Eternity (map 10051000): silent.
pub const NORTON_RESIDENT_3: EventDef = event_def(11000204, "Script.M10051000.S11000204", EventKind::Npc, silent);
/// Norton Kingdom Resident (11000205), Northern Edge of Eternity (map 10051000): hints at the way ahead.
pub const NORTON_RESIDENT_4: EventDef = event_def(11000205, "Script.M10051000.S11000205", EventKind::Npc, up_ahead);
/// Norton Kingdom Resident (11000206), Northern Edge of Eternity (map 10051000): silent.
pub const NORTON_RESIDENT_5: EventDef = event_def(11000206, "Script.M10051000.S11000206", EventKind::Npc, silent);
/// Norton Kingdom Resident (11000207), Northern Edge of Eternity (map 10051000): warns of danger ahead.
pub const NORTON_RESIDENT_6: EventDef = event_def(11000207, "Script.M10051000.S11000207", EventKind::Npc, dangerous);

fn silent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, SILENT) })
}

fn dangerous(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, DANGEROUS) })
}

fn up_ahead(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Up ahead...$R;") })
}

// ---- Igloo (30170000) ---------------------------------------------------------------------------------------------

/// The character mask key of the Igol statue quest flags.
const YGL: &str = "YGL";
const STATUES: [u32; 6] = [10011502, 10019201, 10019301, 10019401, 10022001, 10030004];
const STATUE_LIST: &str = "$PThe statues I want to see are$R;Statue Ore Spirit$R;Statue Mandragora$R;Statue Ice Spirit$R;Statue Fishman$R;Statue Teddy$R;Statue Circuit Machine$R;those six$R;$PFire-attribute statues, well,$R;summoning them in cold Norsen seems pitiful$R;so I'll skip those$R;$RThanks for your help$R;";

/// Iwa (11000208), Igloo (map 30170000): statue collection quest for merchants.
pub const IWA: EventDef = event_def(11000208, "Script.M30170000.S11000208", EventKind::Npc, iwa);

fn iwa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, job) = ctx.pc_mut(|pc| (pc.level(), pc.job))?;
        if level > 44 && matches!(job, PcJob::MERCHANT | PcJob::TRADER | PcJob::GAMBLER) {
            let (done, gave, started) = ctx.pc_mut(|pc| {
                let m = &pc.c_mask;
                (
                    m.test(YGL, YGLFlags::StatueQuestDone as i32),
                    m.test(YGL, YGLFlags::GaveStatue as i32),
                    m.test(YGL, YGLFlags::StatueQuestStarted as i32),
                )
            })?;
            if done {
                return ctx.say(131, "The Ice Spirit! So beautiful$R;");
            }
            if gave {
                return iwa_reward(ctx);
            }
            if started {
                let mut all = true;
                for id in STATUES {
                    all = all && ctx.count_item(id)? >= 1;
                }
                if all {
                    ctx.pc_mut(|pc| pc.c_mask.set_value(YGL, YGLFlags::GaveStatue as i32, true))?;
                    ctx.say(131, "You actually brought them all!$R;Wow......$R;Let me have a look...$R;")?;
                    ctx.say(131, "Showed him the statues$R;")?;
                    ctx.say(131, "Wow! The Ice Spirit statue is so beautiful,$R;I'll go with this one$R;$RAt my age,$R;it's a bit embarrassing$R;$P...$R;Whatever......$R;$RAlright! I'll choose this one$R;Selected the Ice Spirit statue!$R;")?;
                    return iwa_reward(ctx);
                }
                return ctx.say(131, STATUE_LIST);
            }
            ctx.say(131, "Looks like you're a merchant?$R;Which statue do you use?$R;")?;
            let name = ctx.pc_mut(|pc| pc.name.clone())?;
            ctx.say(131, &format!("Hmm$R;Which statue does {name} use?!$R;How was it after using it?$R;Want to try a different statue?$R;$PThough Acropolis has all kinds of statues,$R;I have lots of things to do here$R;and can't just leave Norsen$R;$RCould you bring me various statues to look at?$R;$POf course I'll give you a reward$R;I don't want to keep the statues, just want a look$R;$RI'll return them after I've seen them$R;How about it?$R;"))?;
            if ctx.select("What to do?", "", &["No thanks", "Got it"]).await? == 2 {
                ctx.pc_mut(|pc| pc.c_mask.set_value(YGL, YGLFlags::StatueQuestStarted as i32, true))?;
                ctx.say(131, &format!("Thanks! Thank you so much$R;{STATUE_LIST}"))?;
            }
            return Ok(());
        }
        ctx.say(131, "...!!$R Are you$R from Aclonia?$R;$PIt's rare for someone to find this remote place!$R Are you cold?$R Come warm yourself up.$R;")
    })
}

/// The statue reward: a female or male outfit once the statues were shown.
fn iwa_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let female = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
    let reward = if female { 50013650 } else { 50025750 };
    if ctx.check_inventory(reward, 1)? {
        ctx.pc_mut(|pc| pc.c_mask.set_value(YGL, YGLFlags::StatueQuestDone as i32, true))?;
        // gift: quest reward, once per character, guarded by `StatueQuestDone` set just before
        ctx.give_item(reward, 1, 0, 0)?;
        return ctx.say(131, "Take your reward$R;How is it? Satisfied?$R;");
    }
    ctx.say(131, "I'll give you a reward$R;Trim down your luggage first, then come back$R;")
}

// ---- Igloo (30170001) ---------------------------------------------------------------------------------------------

const GURUDO: u32 = 11000582;
const IWA_2: u32 = 11000587;
const ANTIDOTE_FRUIT: u32 = 10003200;

/// Iwa (11000587), Igloo (map 30170001): merchant job-change delivery of 'Antidote Fruits'.
pub const IWA_IGLOO: EventDef = event_def(IWA_2, "Script.M30170001.S11000587", EventKind::Npc, iwa_igloo);

fn iwa_igloo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::CollectingYellowFlour))? {
            return ctx.say(131, "Thanks so much for the 'Antidote Fruits'~$R;");
        }
        antidote_delivery(ctx)
    })
}

/// Panicked Gurudo (11000582), Igloo (map 30170001): merchant job-change delivery of 'Antidote Fruits'.
pub const PANICKED_GURUDO: EventDef =
    event_def(GURUDO, "Script.M30170001.S11000582", EventKind::Npc, panicked_gurudo);

fn panicked_gurudo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { antidote_delivery(ctx) })
}

/// The 'Antidote Fruits' hand-in to Gurudo during the merchant job change.
fn antidote_delivery(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, collecting) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (
            m.test_flag(Job2X_12::JobChangeStarted),
            m.test_flag(Job2X_12::CollectingAntidoteFruit) && !m.test_flag(Job2X_12::GaveAntidoteFruit),
        )
    })?;
    if !started {
        return Ok(());
    }
    if collecting {
        ctx.say_npc(GURUDO, 131, "Why are you so slow!!$R;$RSlower than me!!$R What in the world are you doing?!$R;")?;
        ctx.say_npc(IWA_2, 131, "Mr... Mr. Gurudu$R it's deserted out there and freezing too...$R there's nothing I can do$R;")?;
        ctx.say_npc(GURUDO, 131, "Hey hey!!$R Your posture is all wrong! Posture!$R Back when I was young... hm?$R;")?;
        if ctx.count_item(ANTIDOTE_FRUIT)? >= 10 {
            ctx.take_item(ANTIDOTE_FRUIT, 10)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Job2X_12::GaveAntidoteFruit, true);
                pc.c_mask.set_flag(Job2X_12::CollectingYellowFlour, true);
                pc.c_mask.set_flag(Job2X_12::CollectingAntidoteFruit, false);
            })?;
            ctx.say_npc(GURUDO, 131, "10 'Antidote Fruits'$R looks correct$R;$RFollowing customers' orders$R and delivering goods accurately$R is the most important thing for a merchant$R;")?;
            return ctx.say_npc(GURUDO, 131, "Now, the next delivery destination is...$R Hey hey, you sure complain a lot!$R;$PCould you deliver$R 10 portions of 'Giant Wheat Flour' to that guy Gabriel in the eastern village?$R;$RI'll head over later too...$R Thanks for your help$R;");
        }
        return ctx.say_npc(GURUDO, 131, "That's not 10 'Antidote Fruits'!!$R Bring them again!$R;");
    }
    ctx.say_npc(GURUDO, 131, "Deliver 10 portions of 'Giant Wheat Flour'$R to that guy Gabriel in the eastern village$R;$RThanks for your help$R;")
}

// ---- Frozen Mine, third basement (20012000) ---------------------------------------------------------------------

/// Eureka (11000102), Frozen Mine third basement (map 20012000): shop.
pub const EUREKA: EventDef = event_def(11000102, "Script.M20012000.S11000102", EventKind::Npc, eureka);

fn eureka(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Ahhhh…$R;Because the monsters are wandering around$R;It's so scary$R;$PBut I can't just keep trembling!$R;$RThe tougher the times, the harder I must work$R;Even if it's just business, let me give it a try$R;")?;
        match ctx.select("Welcome……", "", &["Buy", "Sell", "Do nothing"]).await? {
            1 => ctx.open_shop_buy(65).await?,
            2 => ctx.say(131, "Oh! I forgot the calculator…$R;Without a calculator I can't calculate$R;What a disaster$R;")?,
            3 => ctx.say(131, "Ahh…$R;How long do I have to stay here?$R;")?,
            _ => {}
        }
        Ok(())
    })
}

// ---- Granary Region (10068000) ------------------------------------------------------------------------------------

/// Choice of Fate (12002065), Granary Region (map 10068000): sign.
pub const CHOICE_OF_FATE: EventDef = event_def(12002065, "Script.M10068000.S12002065", EventKind::Npc, choice_of_fate);

fn choice_of_fate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "To the west, the land that continues 'life'$R;To the east, the island that transcends 'death'$R;")
    })
}

/// Pastel City Entrance (12002064), Granary Region (map 10068000): sign.
pub const PASTEL_CITY_ENTRANCE: EventDef =
    event_def(12002064, "Script.M10068000.S12002064", EventKind::Npc, pastel_city_entrance);

fn pastel_city_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is Faist City$R;                     Faist Council$R;") })
}

// ---- Iron Volcano (10064000) --------------------------------------------------------------------------------------

/// Al (11000552), Iron Volcano (map 10064000): warns of the falling ash.
pub const AL: EventDef = event_def(11000552, "Script.M10064000.S11000552", EventKind::Npc, al);

fn al(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Ah,$R;this is truly dangerous.$R;The volcanic ash falling from the sky$Ris really frightening.$R;$PI was almost hit just now.$R;It really comes down fast.$R;If you think it's dangerous,$R;you'd best take cover in the shelter.$R;")
    })
}

const BUTTERFLY: &str = "......$R;";

/// Flame Butterfly (12003000), Iron Volcano (map 10064000): silent.
pub const FLAME_BUTTERFLY_1: EventDef =
    event_def(12003000, "Script.M10064000.S12003000", EventKind::Npc, flame_butterfly);
/// Flame Butterfly (12003001), Iron Volcano (map 10064000): silent.
pub const FLAME_BUTTERFLY_2: EventDef =
    event_def(12003001, "Script.M10064000.S12003001", EventKind::Npc, flame_butterfly);

fn flame_butterfly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, BUTTERFLY) })
}

pub static EVENTS: &[EventDef] = &[
    HEIR,
    ONIGIRI_KADO,
    PARTY_RECRUITMENT_PLAZA,
    EARTH_SPIRIT,
    KUNTAS,
    ISTOH_SIGNPOST,
    NIM_CHIEF,
    STRANDED_ADVENTURER,
    NORTON_RESIDENT_1,
    NORTON_RESIDENT_2,
    NORTON_RESIDENT_3,
    NORTON_RESIDENT_4,
    NORTON_RESIDENT_5,
    NORTON_RESIDENT_6,
    IWA,
    IWA_IGLOO,
    PANICKED_GURUDO,
    EUREKA,
    CHOICE_OF_FATE,
    PASTEL_CITY_ENTRANCE,
    AL,
    FLAME_BUTTERFLY_1,
    FLAME_BUTTERFLY_2,
];
