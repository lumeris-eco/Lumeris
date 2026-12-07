//! Tonka Island interiors: the Town Hall with the mayor's Flying Garden registration, the marionette and machine
//! workshops with their material trades and synthesis, the Marionette Laboratory, the Dolls Army, Marionest and
//! Machinery headquarters.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{FGarden, Neko_05, Neko_06, Tangka};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// True when the PC is transformed into a marionette.
fn is_marionette(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.marionette.is_some())
}

// ---- Tonka Town Hall (30151000) ----------------------------------------------------------------------------------

/// Merchant Steward Deputy (11001299), Tonka Town Hall (map 30151000): talk about the Merchant Master election.
pub const MERCHANT_STEWARD_DEPUTY: EventDef =
    event_def(11001299, "Script.M30151000.S11001299", EventKind::Npc, merchant_steward_deputy);

fn merchant_steward_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001297, 190, "How do you decide on$R;the Merchant Master~?$R;")?;
        ctx.say_npc(11001299, 190, "...Ours is by election.$R;")?;
        ctx.say_npc(11001298, 190, "Election?$R;")?;
        ctx.say_npc(11001299, 190, "The master's term is at least 3 years.$R;$REvery 3 years, the Merchant Guild$R;Steering Committee opens$R;candidacy and holds an election.$R;")?;
        ctx.say_npc(11001296, 190, "S-sounds kind of complicated.$R;")?;
        ctx.say_npc(11001299, 190, "Mmm, well~$R;To become one, you need the support of$R;Mr. Lulan, the other guild masters,$R;and the legendary merchant$R;Mr. Goldoh too.$R;$PFor that, you have to bloody your hands...$R;")?;
        ctx.say_npc(11001296, 190, "W-wait, that's enough!$R;Enough already, stop!$R;")?;
        ctx.say_npc(11001299, 190, "Heh heh heh......$R;The next master's seat will be mine......$R;")
    })
}

/// Miner Steward Deputy (11001296), Tonka Town Hall (map 30151000): talk about the DOGEZA Battle.
pub const MINER_STEWARD_DEPUTY: EventDef =
    event_def(11001296, "Script.M30151000.S11001296", EventKind::Npc, miner_steward_deputy);

fn miner_steward_deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001299, 190, "How do you decide on$R;the Tatara-be Master?$R;")?;
        ctx.say_npc(11001296, 190, "Hm, well, ours$R;is decided by 'DOGEZA Battle'!$R;")?;
        ctx.say_npc(11001299, 190, "DOGEZA Battle~?$R;That decides the winner?$R;")?;
        ctx.say(190, "What are you saying!$R;It's a fierce, intense battle!$R;$PWe each pour out everything we've got$R;and DOGEZA until we faint!$R;$PThat way we show the other Tatara-be$R;our guts, passion, and$R;love for stone!$R;")?;
        ctx.say_npc(11001296, 190, "Tatara-be are amazing......$R;")
    })
}

/// Tonka Imp (11001053), Tonka Town Hall (map 30151000): asks the mayor to play.
pub const TONKA_IMP: EventDef = event_def(11001053, "Script.M30151000.S11001053", EventKind::Npc, tonka_imp);

fn tonka_imp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Mister Mayor, let's play~!$R;")?;
        ctx.say_npc(11001054, 131, "Sure, let's play together,$R;$Rthe weather's nice too,$R;in a bit, want to go to the park?$R;")?;
        ctx.say(131, "Wow!! Long live the Mayor!!$R;")
    })
}

const TONKA_FLAG: u32 = 31110709;
const REGISTRATION_FEE: i64 = 50000;

/// Tonka Mayor (11001054), Tonka Town Hall (map 30151000): registers a Flying Garden to Tonka for 50,000 gold and
/// hands over the Tonka national flag.
pub const TONKA_MAYOR: EventDef = event_def(11001054, "Script.M30151000.S11001054", EventKind::Npc, tonka_mayor);

fn tonka_mayor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome,$R;adventurer, welcome.$R;$RWhat brings you in today?$R;")?;
        let opts = [
            "Cleaning plan",
            "I'd like to register the Flying Garden",
            "The streetlight is broken",
            "The guard robot is annoying",
            "Do Nothing",
        ];
        match ctx.select("Tell me about it", "", &opts).await? {
            2 => register_garden(ctx).await,
            3 => ctx.say(131, "Thank you for letting me know.$R;We'll have it repaired.$R;"),
            4 => ctx.say(131, "Hahaha!$R;Sounds annoying!$R;$RI get questioned about business stuff every day too.$R;It won't hurt you, just be nice to it.$R;"),
            _ => Ok(()),
        }
    })
}

async fn register_garden(ctx: &mut ScriptCtx) -> ScriptResult {
    let (registered, has_key) =
        ctx.pc_mut(|pc| (pc.a_mask.test_flag(FGarden::GardenRegistered), pc.a_mask.test_flag(FGarden::GotGardenKey)))?;
    if registered {
        return ctx.say(131, "Yes, already registered.$R;");
    }
    if !has_key {
        return ctx.say(131, "Hmm~ looks like you don't have a Flying Garden.$R;");
    }
    ctx.say(131, "Registration costs 50,000 Gold.$R;")?;
    if ctx.select("What now?", "", &["Pay 50,000 Gold", "Forget it"]).await? != 1 {
        return Ok(());
    }
    if ctx.pc_mut(|pc| pc.gold())? <= 49999 {
        return ctx.say(131, "Hmm~ not enough money.$R;");
    }
    if !ctx.check_inventory(TONKA_FLAG, 1)? {
        return ctx.say(131, "How do you have our national flag?$R;");
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::GardenRegistered, true))?;
    // gift: paid with the 50,000 gold taken on the next line, in the same step as the gold check
    ctx.give_item(TONKA_FLAG, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - REGISTRATION_FEE))?;
    ctx.play_sound(2060, false, 100, 50)?;
    ctx.say(131, "Paid 50,000 Gold!$R;")?;
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say(131, &format!("The name is...$R;{name}, correct?$R;$PRegistration complete.$R;Your Flying Garden now uses$R;Tonka as its home base.$R;$RHere, take this Tonka national flag$R;as your certificate.$R;$RPlease accept it.$R;$PWith this as your home base, you can$R;freely use all the services of the$R;Flying Garden Grand Workshop.$R;$RWell then, take care.$R;"))
}

// ---- Leo's Marionette Workshop (30152000) ------------------------------------------------------------------------

const MAGIC_WOOD: u32 = 10016350;
const MARIONETTE_PINO: u32 = 10027000;
const PINO_MATERIALS: [u32; 9] =
    [10018000, 10028300, 10023300, 10023900, 10030500, 10038400, 10021300, 10019800, 10019700];
const SHAME: &str = "Is that so? What a shame...$R;";

/// Leo (11001074), Leo's Marionette Workshop (map 30152000): builds a Marionette Pino from Magic Wood and nine
/// materials.
pub const LEO: EventDef = event_def(11001074, "Script.M30152000.S11001074", EventKind::Npc, leo);

fn leo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MAGIC_WOOD)? < 1 {
            return ctx.say(131, "Not this one.$R;Wrong, not this one either$R;It can't be like this,$R;$PMaking a marionette like this,$R;I'm hardly a pro, more like a beginner.$R;$RWow, I'm done for,$R;$PSorry, today's business ends here$R;$RThere's a woman called Lita on this street$R;she's a marionette artisan, go there!$R;$PHer works are more elegant and prettier$R than mine.$R;$RWow, I'm beyond saving now.$R;");
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Tangka::TalkedToLeo))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Tangka::TalkedToLeo, true))?;
            ctx.say(131, "Wow, this is 'Magic Wood', isn't it?$R;Where did you find it?$R;It's the material for Marionette Pino.$R;Without a doll made from this wood$R;$Ryou cannot infuse the soul of Pino.$R;I thought there were only a few Pinos left in Tonka,$R;and that making new ones was impossible...$R;But for the artisans living in Tonka,$R;making Pino is their greatest pride.$R;I beg you, please give me the chance$R;to help make a 'Marionette Pino'.$R;")?;
        }
        match ctx.select("What now?", "", &["Do Nothing.", "Make Marionette Pino"]).await? {
            1 => ctx.say(131, SHAME),
            2 => make_pino(ctx).await,
            _ => Ok(()),
        }
    })
}

async fn make_pino(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Really? Thank you!!!$R;$PBesides this wood we'll also need$R;'Tin Parts'$R;'Screw'$R;'Nail'$R;'Log'$R;$P'Nut'$R;'Set Screw'$R;'Cloth'$R;'Thread'$R;'Needle'$R;All of these are necessary!!$R;")?;
    for id in PINO_MATERIALS {
        if ctx.count_item(id)? < 1 {
            return ctx.say(131, "All gathered up?$R;");
        }
    }
    ctx.say(131, "Looks like the materials are all gathered$R;")?;
    match ctx.select("What now?", "", &["Do Nothing", "Hand over materials"]).await? {
        1 => ctx.say(131, SHAME),
        2 => {
            ctx.say(131, "Great, say it!$R;$RTime to lend a hand!$R;")?;
            ctx.say(131, "Finally my turn.$R;I've had my fireworks ready for ages$R;")?;
            ctx.fade(1, 0)?;
            ctx.wait(2000)?;
            ctx.fade(0, 0)?;
            let take = PINO_MATERIALS.map(|id| (id, 1)).into_iter().chain([(MAGIC_WOOD, 1)]).collect::<Vec<_>>();
            // security: the materials are re-checked after the menu and traded in one step; a short or full bag
            // changes nothing.
            if !ctx.exchange(&take, &[(MARIONETTE_PINO, 1)])? {
                return Ok(());
            }
            ctx.say(131, "Done, done, all done$R;Never thought I could make a Marionette Pino too...$R;$RThank you!!$R;I don't know how to thank you$R;")?;
            ctx.say(131, "Got 'Marionette Pino'$R;")
        }
        _ => Ok(()),
    }
}

const CRUDE_OIL: u32 = 10022309;
const EXPLOSIVE: u32 = 10001400;
const FLINT: u32 = 10014750;
const HARD_ROCK: u32 = 10014650;
const LIZARD_TAIL: u32 = 10035600;
const AWKWARD: &str = "Hmm, can't take from someone for nothing,$R it'd be a bit awkward,$R;";

/// Salamander (11001076), Leo's Marionette Workshop (map 30152000): trades crude oil, explosive, flint and hard
/// rock for a Poison Lizard's Tail.
pub const LEO_SALAMANDER: EventDef =
    event_def(11001076, "Script.M30152000.S11001076", EventKind::Npc, leo_salamander);

fn leo_salamander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(CRUDE_OIL)? >= 10
            && ctx.count_item(EXPLOSIVE)? >= 1
            && ctx.count_item(FLINT)? >= 1
            && ctx.count_item(HARD_ROCK)? >= 20
        {
            ctx.say(131, "Excuse me, could you give me$R;10 'Crude Oil',$R;1 'Explosive',$R;1 'Flint',$R;20 'Hard Rock'?$R;")?;
            if ctx.select("What now?", "", &["Don't give", "Give them"]).await? != 2 {
                return Ok(());
            }
            if !ctx.check_inventory(LIZARD_TAIL, 1)? {
                return ctx.say(131, "Hmm, can't take from someone for nothing,$R it'd be a bit awkward,$R;$RI'll show some appreciation,$R;but lighten your inventory and come back.$R;");
            }
            // security: the items are re-checked after the menu and traded in one step.
            let take = [(CRUDE_OIL, 10), (EXPLOSIVE, 1), (FLINT, 1), (HARD_ROCK, 20)];
            if !ctx.exchange(&take, &[(LIZARD_TAIL, 1)])? {
                return Ok(());
            }
            ctx.say(131, AWKWARD)?;
            ctx.say(131, "Whoosh!!$R;")?;
            ctx.say(131, "Take this, then.$R;No, don't make that face.$R;The president will come right out, it'll be fine.$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, "Got 'Poison Lizard's Tail'$R;")?;
            return ctx.say(131, "First put in the hard rocks,$R;then pour crude oil on top,$R;then ignite with flint and wait a bit,$R;$PWhen the fire weakens, sprinkle explosive on the rocks$R while walking on them,$R;$Pthat way it feels like our holy land$R;Iansaus's Iron Volcano$R blazing fiercely.$R;$RThat warm feeling...$R;$PWhen you head back, the order will be complete.$R;$RWow, what a thing to look forward to$R;");
        }
        if is_marionette(ctx)? {
            return ctx.say(131, "Looks like that lad has fallen in love.$R;The other party might be living here$R;another marionette craftsman...$R;Until now he only knew work,$R I thought he didn't know how to court...$R;Time for me to step in.$R;1 'Explosive'$R;1 'Flint'$R;20 'Hard Rock'$R;Order of love.$R;$PIf you have any, share some with me?$R;");
        }
        ctx.say(131, "What is it?$R;")
    })
}

// ---- Rita's Marionette Workshop (30152001) -----------------------------------------------------------------------

const RITA: u32 = 11001075;
const GOLD_DUST: u32 = 10015000;
const UNKNOWN_GEM: u32 = 10011501;

/// Newborn Ore Spirit (11001079), Rita's Marionette Workshop (map 30152001): trades Gold Dust for a Gem Containing
/// Unknown Substance.
pub const NEWBORN_ORE_SPIRIT: EventDef =
    event_def(11001079, "Script.M30152001.S11001079", EventKind::Npc, newborn_ore_spirit);

fn newborn_ore_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(GOLD_DUST)? >= 1 {
            ctx.say(255, "Sparkle! Sparkle!$R;")?;
            ctx.say_npc(RITA, 131, "Excuse me,$R;could you give me 'Gold Dust'?$R;$RThis kid only eats gold dust.$R;Though gold dust is precious,$R;")?;
            if ctx.select("What now?", "", &["Don't give", "Give it"]).await? != 2 {
                return Ok(());
            }
            if !ctx.check_inventory(UNKNOWN_GEM, 1)? {
                ctx.say(255, "Squeak! Squeaaak!!$R;")?;
                return ctx.say_npc(RITA, 131, "Ore Spirit? What is it?$R;$RHm? Reduce inventory?$R;Hmm, I don't quite get it$R;but try lightening your inventory anyway$R;");
            }
            // security: the Gold Dust is re-checked after the menu and traded in one step.
            if !ctx.exchange(&[(GOLD_DUST, 1)], &[(UNKNOWN_GEM, 1)])? {
                return Ok(());
            }
            ctx.say(255, "Here~!$R;")?;
            ctx.say_npc(RITA, 131, "Haha, as a thank you$R;please accept this!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say_npc(0, 131, "Got 'Gem Containing Unknown Substance'$R;");
        }
        if is_marionette(ctx)? {
            return ctx.say(255, "Pupupu...$R;$RShiny pretty powder$R;");
        }
        ctx.say_npc(RITA, 131, "Here, open your mouth, ahh, try this$R;")?;
        ctx.say(255, "Pthbb!$R;")?;
        ctx.say_npc(RITA, 131, "I'm sorry...$R;I wonder what flavor$R Ore Spirit baby food really is?$R;")
    })
}

const NEKOMATA_AKANE_PET: u32 = 10017907;
const AKANE: &str = "Nekomata (Akane)";

/// Rita (11001075), Rita's Marionette Workshop (map 30152001): stone statue and monster design synthesis, the
/// Nekomata (Akane) heart recovery and her chat with Akane.
pub const RITA_ARTISAN: EventDef = event_def(11001075, "Script.M30152001.S11001075", EventKind::Npc, rita);

fn rita(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let akane_shard = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(Neko_06::AnzuQuestStarted)
                && !pc.a_mask.test_flag(Neko_06::GotAnzu)
                && pc.a_mask.test_flag(Neko_05::AkanekoQuestDone)
                && pc.c_mask.test_flag(Neko_06::LearnedRecoveryMethod)
                && !pc.c_mask.test_flag(Neko_06::GotAkanekoShard)
        })?;
        if akane_shard {
            ctx.wait(990)?;
            ctx.show_effect(5058)?;
            ctx.wait(990)?;
            ctx.show_effect(5179)?;
            ctx.wait(1980)?;
            ctx.say(131, "Oh?$R;$RWhat a cute kitten.$R;$RWhat's wrong?$R;")?;
            ctx.say_npc_t(0, 131, "$R(...Ah,$R;$Rthis somehow feels nostalgic...?$R;$RThis presence......... Akane!)$R;", " ")?;
            ctx.say_npc_t(0, 131, "Meow~~~~n!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            ctx.say_npc_t(0, 131, "Recovered the heart of$R'Backpack Demon Nekomata (Akane)'!$R;", " ")?;
            ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
            ctx.say_npc_t(0, 131, "...Mm... Hallelujah...$R;$R......Ah! ...Me...?$R;$R...Anzu? ...Is it Anzu?$R;", AKANE)?;
            ctx.say_npc_t(0, 131, "(Whew...$R;It really was here... thank goodness.)$R;", " ")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotAkanekoShard, true));
        }
        if ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == NEKOMATA_AKANE_PET))? {
            ctx.say(131, "Akane......, welcome back.$R;Have you been well?$R;")?;
            ctx.say_npc_t(0, 131, "(Mhm......)$R;", AKANE)?;
            ctx.say(131, "How is it, is the adventure fun?$R;")?;
            ctx.say_npc_t(0, 131, "(So-so.$R;...Not bad.)$R;", AKANE)?;
            ctx.say(131, "I see, Akane.$R;$RYou're having a great time.$R;$REven if your words don't reach me,$R;I can tell from that face of yours.$R;")?;
            return ctx.say_npc_t(0, 131, "(W-wait, wait!$R;What kind of arbitrary interpretation is that!$R;$RI said so-so!$R;Geez!$R;It's frustrating that words don't get through!)$R;", AKANE);
        }
        ctx.say(131, "Oh my, a customer$R;Welcome welcome$R;")?;
        match ctx.select("What now?", "", &["Make stone statue", "Design monster appearance", "Do Nothing"]).await? {
            1 => ctx.synthese(2038, 1, false).await,
            2 => ctx.synthese(2024, 1, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Camillo's Machine Workshop (30153000) -----------------------------------------------------------------------

const LAPIS_FRAGMENT: u32 = 10013350;
const MOON_FRAGMENT: u32 = 10009107;
const HEART_FRAGMENT: u32 = 10011600;
const CRYSTAL_FRAGMENT: u32 = 10014500;
const STRANGE_CRYSTAL: u32 = 10011000;

/// Ais (11001131), Camillo's Machine Workshop (map 30153000): trades five of each of four fragments for a Strange
/// Crystal.
pub const CAMILLO_AIS: EventDef = event_def(11001131, "Script.M30153000.S11001131", EventKind::Npc, camillo_ais);

fn camillo_ais(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(LAPIS_FRAGMENT)? >= 5
            && ctx.count_item(MOON_FRAGMENT)? >= 5
            && ctx.count_item(HEART_FRAGMENT)? >= 5
            && ctx.count_item(CRYSTAL_FRAGMENT)? >= 5
        {
            ctx.say(255, "Could you give me your$R;5 'Lapis Lazuli Fragments'$R;5 'Moon Fragments'$R;5 'Heart Fragments'$R;5 'Crystal Fragments'$R;$Rplease?$R;")?;
            if ctx.select("What to do?", "", &["Don't give", "Give it to him"]).await? != 2 {
                return Ok(());
            }
            if !ctx.check_inventory(STRANGE_CRYSTAL, 1)? {
                return ctx.say(255, "Thank you!$R;$RThe reward is small,$R but please accept this 'Strange Crystal'.$R;$RLighten your luggage and come back.$R;");
            }
            // security: the fragments are re-checked after the menu and traded in one step.
            let take = [(LAPIS_FRAGMENT, 5), (MOON_FRAGMENT, 5), (HEART_FRAGMENT, 5), (CRYSTAL_FRAGMENT, 5)];
            if !ctx.exchange(&take, &[(STRANGE_CRYSTAL, 1)])? {
                return Ok(());
            }
            ctx.say(255, "Thank you!$R;$RThe reward is small,$R but please accept this 'Strange Crystal'.$R;$PThis is the source of life for the Ice Spirit tribe.$R;We Ice Spirits are born within crystals.$R;$RGo to my homeland, Ice Spirit Island,$R the chief will reward you.$R;$PWe met by chance during my travels,$R but now I want to be with him,$R;so I entrust this crystal to you...$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say(131, "Got a 'Strange Crystal'$R;");
        }
        if is_marionette(ctx)? {
            return ctx.say(255, "For my experiments I need$R;5 'Lapis Lazuli Fragments'$R;5 'Moon Fragments'$R;5 'Heart Fragments'$R;5 'Crystal Fragments'$R;$RIf you have any, could you share some with me?$R;");
        }
        ctx.say(255, "Welcome~$R;Are you here to see Mr. Camilo?$R;")
    })
}

/// Bipedal Robot (12001140), Camillo's Machine Workshop (map 30153000): no dialog.
pub const BIPEDAL_ROBOT: EventDef = event_def(12001140, "Script.M30153000.S12001140", EventKind::Npc, nothing);

/// Camillo (11001073), Camillo's Machine Workshop (map 30153000): machine assembly and container synthesis.
pub const CAMILLO: EventDef = event_def(11001073, "Script.M30153000.S11001073", EventKind::Npc, camillo);

fn camillo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(255, "Hmm......$R;")?;
        ctx.say_npc(11001131, 255, "Mr. Camilo, a customer is here.$R;")?;
        ctx.say(131, "Hmm? Oh... thanks$R;")?;
        let opts = ["Paint the bipedal robot", "Commission machine assembly", "Open 'Container'", "Do Nothing"];
        match ctx.select("Welcome", "", &opts).await? {
            1 => ctx.say(131, "To paint the bipedal robot$R;first take it apart completely,$R;then paint each part.$R;Not just anyone can do this.$R;Just bring me some pigment$R;and I can change the color of the$R bipedal robot.$R;"),
            2 => ctx.synthese(2039, 3, false).await,
            3 => ctx.synthese(2106, 1, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Lydia's Machine Workshop (30153001) -------------------------------------------------------------------------

const PERIDOT: u32 = 10012300;
const ENGINE: u32 = 10030100;

/// Circuit Machine Assistant (11001078), Lydia's Machine Workshop (map 30153001): trades a Peridot for a spare part
/// of the PC's choice.
pub const CIRCUIT_MACHINE_ASSISTANT: EventDef =
    event_def(11001078, "Script.M30153001.S11001078", EventKind::Npc, circuit_machine_assistant);

fn circuit_machine_assistant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(PERIDOT)? >= 1 {
            ctx.say(131, "Please give me that 'Peridot'$R;")?;
            if ctx.select("What to do?", "", &["Don't give", "Give it to him"]).await? != 2 {
                return Ok(());
            }
            if !ctx.check_inventory(ENGINE, 1)? {
                return ctx.say(131, "Thank you so much$R;I don't know what to say$R;$RIt's not anything precious,$R;but please accept this as a token of my appreciation.$R;$ROh dear, you have too much luggage$R;");
            }
            ctx.say(131, "Thank you so much$R;I sincerely appreciate it.$R;$RThis is one of my spare parts.$R I'm not sure if it suits you,$R;but please accept it if you'd like.$R;")?;
            let opts = ["Engine", "Circuit Machine Model", "Handheld Computer"];
            let (part, got) = match ctx.select("Which part would be good?", "", &opts).await? {
                1 => (ENGINE, "Got an 'Engine'$R;"),
                2 => (10030002, "Got a 'Circuit Machine Model'$R;"),
                3 => (10030200, "Got a 'Handheld Computer'$R;"),
                _ => return Ok(()),
            };
            // security: the Peridot is re-checked after the menu and traded for the part in one step (taken before
            // the part is given).
            if !ctx.exchange(&[(PERIDOT, 1)], &[(part, 1)])? {
                return Ok(());
            }
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say(131, got);
        }
        if is_marionette(ctx)? {
            return ctx.say(131, "Please, please$R;$RGems... yes!!$R;Even just gems would lift my spirits.$R;$PEven cheap gems would do.$R;$REmerald peridot... that's it!!$R;Could you give me an emerald peridot?$R;");
        }
        ctx.say(131, "Trembling......$R;")
    })
}

/// Lydia (11001077), Lydia's Machine Workshop (map 30153001): frustrated by a broken machine.
pub const LYDIA: EventDef = event_def(11001077, "Script.M30153001.S11001077", EventKind::Npc, lydia);

fn lydia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Oh, really, why isn't this working$R;$RWhere exactly is the problem?$R;What a mess.$R;Ugh, I'm so frustrated.$R;$PWaah, ah,$R;I can't hear, I can't hear you.$R;$RAngry!!!!!!$R;")
    })
}

// ---- Marionette Laboratory No. 1 (30154000) ----------------------------------------------------------------------

/// Event Puppet Institute (11001132), Marionette Laboratory No. 1 (map 30154000): quizzes the Mandrake on
/// multiplication.
pub const PUPPET_INSTITUTE_QUIZ: EventDef =
    event_def(11001132, "Script.M30154000.S11001132", EventKind::Npc, puppet_institute_quiz);

fn puppet_institute_quiz(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11001132, 131, "This kid is really smart$R;Look at this$R;$RWhat's 382 times 293?$R;")?;
        ctx.say_npc(11001136, 131, "It's 111926$R;")?;
        ctx.say_npc(11001132, 131, "Hmm, hold on$R;2 times 3 is 6, 2 times 9 is 8...$R;$RFinally... hmm...$R;")
    })
}

/// Event Puppet Institute (11001133), Marionette Laboratory No. 1 (map 30154000): one part is left over.
pub const PUPPET_INSTITUTE_PART: EventDef =
    event_def(11001133, "Script.M30154000.S11001133", EventKind::Npc, puppet_institute_part);

fn puppet_institute_part(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Hmm, one part left,$R;what's going on?$R;") })
}

/// Event Puppet Institute (11001134), Marionette Laboratory No. 1 (map 30154000): shows off a "Fishman fry".
pub const PUPPET_INSTITUTE_FRY: EventDef =
    event_def(11001134, "Script.M30154000.S11001134", EventKind::Npc, puppet_institute_fry);

fn puppet_institute_fry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Senior, please take a look at this,$R;this is a Fishman fry! A fry!!$R;$RIt's the discovery of the century!!$R;")?;
        ctx.say_npc(11001135, 131, "Oh? Really?$R;It looks like a tadpole to me.$R;")?;
        ctx.say(131, "No no, look closely here$R;the legs are coming out, see?$R;$RWhen this grows up, it'll become$R the legs of a Fishman.$R;Wow, truly amazing.$R;")
    })
}

/// Event Puppet Institute (11001135), Marionette Laboratory No. 1 (map 30154000): sees only a tadpole.
pub const PUPPET_INSTITUTE_SENIOR: EventDef =
    event_def(11001135, "Script.M30154000.S11001135", EventKind::Npc, puppet_institute_senior);

fn puppet_institute_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "However I look at it, it's a tadpole...$R;") })
}

/// Mandrake (11001136), Marionette Laboratory No. 1 (map 30154000): speaks only to a marionette.
pub const LAB_MANDRAKE: EventDef = event_def(11001136, "Script.M30154000.S11001136", EventKind::Npc, lab_mandrake);

fn lab_mandrake(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_marionette(ctx)? {
            return ctx.say(131, "This one seems to have serious problems with calculation.$R;");
        }
        ctx.say(131, "......$R;")
    })
}

// ---- Dolls Army Headquarters (30155000) --------------------------------------------------------------------------

/// Dors Army Hallelujah (11001128), Dolls Army Headquarters (map 30155000): guards the marionette warehouse.
pub const DORS_ARMY_HALLELUJAH: EventDef =
    event_def(11001128, "Script.M30155000.S11001128", EventKind::Npc, dors_army_hallelujah);

fn dors_army_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_marionette(ctx)? {
            return ctx.say(131, "Huh? Already time to swap shifts?$R;$POh...$Rit's a passing marionette,...$R;$RSigh......$RNot sure when shift change is.$R;I'd like to head home and read a book...$R;");
        }
        ctx.say(131, "This is the marionette storage warehouse.$R;$RNo entry for unauthorized personnel, please leave.$R;")
    })
}

/// Dors Army Soldier (11001127), Dolls Army Headquarters (map 30155000): sends the PC back out to Tonka (map
/// 10062000).
pub const DORS_ARMY_SOLDIER: EventDef =
    event_def(11001127, "Script.M30155000.S11001127", EventKind::Npc, dors_army_soldier);

fn dors_army_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the Dorse Army Headquarters.$R;If you have no business here, please leave.$R;")?;
        ctx.warp(10062000, 174, 122)
    })
}

// ---- Marionest Headquarters (30156000) ---------------------------------------------------------------------------

/// Ais (11001066), Marionest Headquarters (map 30156000): speaks only to a marionette.
pub const MARIONEST_AIS: EventDef = event_def(11001066, "Script.M30156000.S11001066", EventKind::Npc, marionest_ais);

fn marionest_ais(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_marionette(ctx)? {
            return ctx.say(255, "$RIt's cooler in this room.$R;Mr. Fire Lizard up front and I$R are adjusting the temperature.$R;");
        }
        ctx.say(255, "......$R;")
    })
}

/// Event Puppet Representative (11001028), Marionest Headquarters (map 30156000): has a headache.
pub const PUPPET_REPRESENTATIVE: EventDef =
    event_def(11001028, "Script.M30156000.S11001028", EventKind::Npc, puppet_representative);

fn puppet_representative(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ah, my head hurts.$R;") })
}

/// Salamander (11001067), Marionest Headquarters (map 30156000): speaks only to a marionette.
pub const MARIONEST_SALAMANDER: EventDef =
    event_def(11001067, "Script.M30156000.S11001067", EventKind::Npc, marionest_salamander);

fn marionest_salamander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_marionette(ctx)? {
            return ctx.say(255, "Hm?$R;What is it?$R;");
        }
        ctx.say(255, "......$R;")
    })
}

// ---- Machinery Headquarters (30157000) ---------------------------------------------------------------------------

/// Machinist Representative (11001052), Machinery Headquarters (map 30157000): item shop 178.
pub const MACHINIST_REPRESENTATIVE: EventDef =
    event_def(11001052, "Script.M30157000.S11001052", EventKind::Npc, machinist_representative);

fn machinist_representative(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(178).await,
            _ => Ok(()),
        }
    })
}

/// Subordinate No.1 (11001068), Machinery Headquarters (map 30157000): the guard robot call about the stopped robot.
pub const SUBORDINATE_NO1: EventDef =
    event_def(11001068, "Script.M30157000.S11001068", EventKind::Npc, subordinate_no1);

const COMMUNICATOR: &str = "Communicator";

fn subordinate_no1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 131, "Beep! Beep beep! Beep beep beep~!$R;", COMMUNICATOR)?;
        ctx.say(255, "Mr. Representative,$R;$Rthe guard robot is calling.$R;")?;
        ctx.say_npc(11001052, 131, "Patch it through$R;")?;
        ctx.say_npc_t(0, 131, "Beep! Beep beep! Beep beep beep~!$R;$PThis is the guard robot.$R;Found a stopped robot in the road.$R;$RIt's blocking traffic, request to remove it. Please confirm.$R;", COMMUNICATOR)?;
        ctx.say_npc(11001052, 131, "Hmm,$R;$PHmm... wait a moment.$R;Where did this happen?$R;")?;
        ctx.say_npc_t(0, 131, "In front of the Mechanic Master HQ.$R;", COMMUNICATOR)?;
        ctx.say_npc(11001052, 131, "Then, hold on$R;$PIsn't that one of your robots? (whisper)$R;")?;
        ctx.say(255, "Y-yes, sorry (whisper)$R;")?;
        ctx.say_npc(11001052, 131, "Ugh......$R;$RGuard robot, can you hear me?$R;Don't remove it, just continue your patrol duty.$R;")?;
        ctx.say_npc_t(0, 131, "What's the reason?$R;$RAccording to the rules,$R I have to remove robots$R that are stopped in the road.$R;", COMMUNICATOR)?;
        ctx.say_npc(11001052, 131, "The reason...$R;is because... it's our robot...$R;")?;
        ctx.say_npc_t(0, 131, "That's not a valid reason$R;", COMMUNICATOR)?;
        ctx.say_npc(11001052, 131, "I'll clear it right away... give us face...$R;")?;
        ctx.say_npc_t(0, 131, "That violates the rules.$R;I cannot follow the order.$R;$RBeginning removal.$R;", COMMUNICATOR)?;
        ctx.say_npc_t(0, 131, "Ka-ka-ka-ka!$R;Boom boom~~~~~~~!!!!$R;", "Sound from outside")?;
        ctx.say(255, "End of report.$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    MERCHANT_STEWARD_DEPUTY,
    MINER_STEWARD_DEPUTY,
    TONKA_IMP,
    TONKA_MAYOR,
    LEO,
    LEO_SALAMANDER,
    NEWBORN_ORE_SPIRIT,
    RITA_ARTISAN,
    CAMILLO_AIS,
    BIPEDAL_ROBOT,
    CAMILLO,
    CIRCUIT_MACHINE_ASSISTANT,
    LYDIA,
    PUPPET_INSTITUTE_QUIZ,
    PUPPET_INSTITUTE_PART,
    PUPPET_INSTITUTE_FRY,
    PUPPET_INSTITUTE_SENIOR,
    LAB_MANDRAKE,
    DORS_ARMY_HALLELUJAH,
    DORS_ARMY_SOLDIER,
    MARIONEST_AIS,
    PUPPET_REPRESENTATIVE,
    MARIONEST_SALAMANDER,
    MACHINIST_REPRESENTATIVE,
    SUBORDINATE_NO1,
];
