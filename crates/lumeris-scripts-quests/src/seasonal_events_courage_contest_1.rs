//! Courage Contest haunted house: the Mystery Squad guides, the Room of Fear props, the corridor clock and the young
//! girl of the secret room.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Obake;

const KRIM: &str = "Mystery Squad Member Krim";
const GREEDY: &str = "Mystery Squad Member Greedy";
const GIRL: &str = "Young Girl";
const SECRET_ROOM: u32 = 50049000;

fn has(ctx: &mut ScriptCtx, f: Obake) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set(ctx: &mut ScriptCtx, f: Obake, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, on))
}

/// A narration line without a speaker face.
fn inner(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(0, 0, msg, "")
}

/// A line spoken by the PC.
fn me(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(0, 65535, msg, " ")
}

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Waiting Room (30091006) -------------------------------------------------------------------------------------

/// Mystery Squad Member Krim (18000006), Waiting Room (map 30091006): tells the house's story and sends the PC into
/// the main building.
pub const KRIM_EVENT: EventDef = event_def(18000006, "Script.M30091006.S18000006", EventKind::Npc, krim);

fn krim(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hey, welcome.$R;To this house of horror.$R;$P......$R;Did you notice the fence$R;in front of this house?$R;", KRIM)?;
        me(ctx, "Fence......?$R;")?;
        ctx.say_t(131, "Yes, a fence.$R;There's a fence in front of the house$R;so no one can$R;get in.$R;$PIt was already like that$R;before we converted this house$R;into a haunted house.$R;$PThis house has a bit$R;of a story to it.$R;", KRIM)?;
        ctx.play_sound(2446, false, 100, 50)?;
        ctx.say_t(131, "To begin with, the structure of this house$R;is very strange.$R;$PIf you go further from here,$R;there's one main building$R;connecting to other rooms.$R;$PFrom there you can go to a basement$R;and two other rooms.$R;However.$R;", KRIM)?;
        ctx.play_sound(2554, false, 100, 50)?;
        ctx.say_t(131, "Structurally, there should be$R;one more room.$R;$PI noticed it while$R;renovating the inside......$R;$PHowever, there's no passage$R;or stairs to that room.$R;And we don't even know$R;exactly where it is.$R;What could it be?$R;This room.$R;", KRIM)?;
        ctx.say_t(131, "The fence in front of the house.$R;And this mysterious room.$R;Heheh, there might be$R;something in this house.$R;$P......Oh, that's right.$R;There's one more story$R;I should tell you.$R;", KRIM)?;
        ctx.say_t(131, "It seems a pair of sisters$R;lived in this house.$R;$PThey were said to be$R;very close to each other.$R;$PHowever, one day$R;the older sister suddenly disappeared.$R;Why she disappeared, no one knows.$R;But she vanished suddenly,$R;as if spirited away.$R;$PThe younger sister kept waiting for her beloved sister.$R;But her sister never returned.$R;$PThe younger sister waited$R;every single day.$R;$PWithout eating$R;or going outside.$R;$PFor days and days.$R;$PFor years and years.$R;$PEventually, her hair$R;turned white,$R;and her back gradually bent.$R;$PStill time flowed on.$R;Endlessly.$R;Her hair grew whiter and thinner,$R;and eventually she stopped breathing......$R;$PBut, what's more,$R;her presence$R;doesn't disappear.$R;$PThis began to be rumored$R;among the townspeople, and now$R;everyone says together.$R;", KRIM)?;
        ctx.play_sound(2236, false, 100, 50)?;
        ctx.say_t(131, "\"In this mansion,$R;even as a soul, she$R;still lives\"......they say.$R;$PI also felt her presence$R;several times when we were$R;creating the haunted house.$R;But when I turned around, no one was there.$R;But surely something$R;is following me.$R;Step by step.$R;$PAnd then, I'd suddenly$R;turn around, but no one would be there.$R;$PBut as I walked,$R;the gap gradually$R;got closer.$R;$PLittle by little, little by little......$R;$PLittle by little, little by little......$R;$PWhen I quickened my pace$R;out of dread, the presence$R;approached even faster.$R;Tap, tap,$R;tap, tap......like that.$R;", KRIM)?;
        ctx.say_t(131, "How is it?$R;The haunted house......$R;Maybe if you count the number$R;of tricks, you'll find$R;more than what we made.$R;Something like that$R;could happen.$R;", KRIM)?;
        ctx.play_sound(2234, false, 30, 100)?;
        ctx.say_t(131, "Just kidding.$R;Heheheh......$R;$POh, please don't$R;look at me like that.$R;Now, will you go$R;further from here?$R;", KRIM)?;
        if ctx.select("Go to the haunted house's main building?", "", &["Steel myself and enter!", "Yikes...... I'm leaving!"]).await? == 1 {
            ctx.say_t(131, "Then I'll send you$R;to the main building.$R;By the way, the haunted house$R;has 3 rooms in total$R;besides the main building.$R;A basement and 2 ordinary rooms.$R;$POh yes.$R;Somewhere in the main building, I've$R;prepared something to point the way$R;for you. Please find it.$R;$PAlso......$R;It might be quite noisy$R;inside the haunted house.$R;But you should listen$R;carefully to their voices.$R;$PAlso, somewhere in the main building$R;Paruru is there,$R;if you talk to her$R;you can escape.$R;$PNow, do your best.$R;I wish you good luck.$R;$PIf you make it out safely,$R;talk to Vice Captain Mishia$R;near the exit.$R;She said she's going to$R;take a survey.$R;", KRIM)?;
            ctx.play_sound(2554, false, 100, 50)?;
            ctx.say_t(131, "......If you can escape$R;safely, that is.$R;Hehehehehe......$R;", KRIM)?;
            ctx.warp(20117001, 10, 57)?;
        }
        Ok(())
    })
}

// ---- Room of Fear (30098001) -------------------------------------------------------------------------------------

/// Painting (18000062), Room of Fear (map 30098001): a torn picture that turns into a face.
pub const TORN_PAINTING: EventDef = event_def(18000062, "Script.M30098001.S18000062", EventKind::Npc, torn_painting);

fn torn_painting(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        inner(ctx, "It's a torn picture......$R;What kind of picture$R;was it originally?$R;")?;
        inner(ctx, "The torn part$R;gradually starts to look$R;like a person's face......$R;")?;
        ctx.play_sound(2234, false, 30, 100)?;
        inner(ctx, "N-no$R;It really is a person's face!$R;$PUnable to help myself, I touched$R;it to confirm.$R;")?;
        ctx.play_sound(2101, false, 30, 100)?;
        inner(ctx, "Somewhere, I heard$R;the sound of something opening......$R;")
    })
}

/// Painting (18000063), Room of Fear (map 30098001): on the second run shows the two sisters and opens the door.
pub const SISTERS_PAINTING: EventDef =
    event_def(18000063, "Script.M30098001.S18000063", EventKind::Npc, sisters_painting);

fn sisters_painting(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Obake::SecondRun)? {
            ctx.play_sound(2554, false, 100, 50)?;
            inner(ctx, "Two young girls are$R;depicted in this picture.$R;A girl with long hair and$R;a girl with short hair.$R;The two girls are smiling$R;in front of a house.$R;$P......Looking carefully,$R;the long-haired girl$R;looks similar to that$R;ghost.$R;$PTwo seemingly close sisters.$R;But there's something off about it.$R;Where could it be?$R;$PWhere is that strange feeling$R;coming from?$R;$PI got closer and$R;looked carefully.$R;$P......$R;")?;
            inner(ctx, "Both of their$R;eyes aren't smiling at all.$R;$P......Despite that,$R;they're making expressions$R;like they're smiling$R;looking this way.$R;$PAlso, the house drawn behind$R;the sisters......$R;")?;
            ctx.play_sound(2236, false, 100, 50)?;
            inner(ctx, "It looks like someone is$R;standing inside it!$R;$PAt first glance$R;it depicts a very peaceful$R;scene, however,$R;$PI noticed it's a very$R;eerie picture......$R;")?;
            return set(ctx, Obake::DoorOpened, true);
        }
        inner(ctx, "It's some kind of picture......$R;It's old and$R;I can't really tell$R;what's drawn on it.$R;")
    })
}

const SWITCH_SEEN: &str = "Many things are placed here......$R;Among them$R;I can see something like a switch.$R;";
const EXIT_NOTE: &str = "There's something written on the exit door.$R;$P\"Escape through$R;the final exit.\"$R;";

/// Switch (18000064), Room of Fear (map 30098001): toggles the exit doors, takes the clock key and on the second run
/// finds the girl's black orb.
pub const SWITCH: EventDef = event_def(18000064, "Script.M30098001.S18000064", EventKind::Npc, switch);

fn switch(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Obake::BlackOrbUsed)? {
            return inner(ctx, "What was$R;that just now......$R;");
        }
        if has(ctx, Obake::SecondRun)? {
            inner(ctx, SWITCH_SEEN)?;
            ctx.play_sound(2236, false, 100, 50)?;
            inner(ctx, "Next to the switch......$R;Looking carefully, I see some kind of hole!$R;$PI feel like I can see something at the bottom of the hole.$R;Like something is glowing......$R;")?;
            if ctx.select("Reach into the bottom of the hole?", "", &["Reach in!", "Don't bother"]).await? == 1 {
                inner(ctx, "I slowly put my hand in......$R;Surprisingly deep.$R;Looking under the table,$R;it feels like it goes through$R;the support pillar.$R;")?;
                ctx.play_sound(2446, false, 100, 50)?;
                ctx.play_sound(2661, false, 100, 50)?;
                inner(ctx, "Sweat is dripping down.$R;$P(What in the world is this?)$R;$PSomething......$R;$PSomething is grabbing my arm......$R;$Pg$R;$Pr$R;$Pa$R;$Pb$R;$Pbing!$R;")?;
                ctx.play_sound(2422, false, 100, 50)?;
                inner(ctx, "Whoaaaaaaaaaa!$R;")?;
                ctx.play_sound(2445, false, 100, 50)?;
                inner(ctx, "I hurriedly shake it off$R;and pull my hand out.$R;$PI quickly peer inside.$R;Then......$R;Something is glowing deep in the hole.$R;")?;
                ctx.play_sound(3261, false, 100, 50)?;
                inner(ctx, "Something is glaring$R;at me.$R;$PWhoaaaaaaaaaaa!$R;")?;
                ctx.play_sound(2443, false, 100, 50)?;
                ctx.say_npc_t(0, 0, "Ahahahahahaha!$R;$PFOUND IT!$R;FOUND IT!!$R;That is......$R;MY......!$R;Ahahahahahaha!$R;", GIRL)?;
                inner(ctx, "(Could it be......$R;this black orb$R;I picked up outside?)$R;")?;
                set(ctx, Obake::BlackOrbUsed, true)?;
            }
            return Ok(());
        }
        if has(ctx, Obake::GotKey2)? {
            return inner(ctx, EXIT_NOTE);
        }
        if has(ctx, Obake::GotKey)? {
            inner(ctx, EXIT_NOTE)?;
            inner(ctx, "Looking carefully next to the switch$R;I can see something like$R;a keyhole......$R;$PI tried the key I obtained$R;from the old clock.$R;")?;
            ctx.play_sound(2101, false, 100, 50)?;
            inner(ctx, "The size seems perfect.$R;I'll try to turn the key......$R;")?;
            ctx.play_sound(2101, false, 100, 50)?;
            inner(ctx, "Somewhere, I heard the sound of a door opening......$R;")?;
            return set(ctx, Obake::GotKey2, true);
        }
        if has(ctx, Obake::SwitchActive)? {
            inner(ctx, SWITCH_SEEN)?;
            if ctx.select("Press it?", "", &["Press!", "Don't press!"]).await? == 1 {
                ctx.play_sound(2101, false, 100, 50)?;
                inner(ctx, "With a sound, the door behind me$R;opened!$R;")?;
                ctx.play_sound(2101, false, 100, 50)?;
                inner(ctx, "However,$R;the final exit door$R;has closed......$R;There's something written on the exit door.$R;$P\"Find the$R;Marionette Room\"......$R;")?;
                return set(ctx, Obake::SwitchActive, false);
            }
        }
        inner(ctx, SWITCH_SEEN)?;
        if ctx.select("Press it?", "", &["Press!", "Don't press!"]).await? == 1 {
            ctx.play_sound(2101, false, 100, 50)?;
            inner(ctx, "With a sound, the final exit door$R;opened!$R;")?;
            ctx.play_sound(2101, false, 100, 50)?;
            inner(ctx, "However,$R;the door behind me has$R;closed......$R;")?;
            set(ctx, Obake::SwitchActive, true)?;
        }
        Ok(())
    })
}

// ---- Room of Fear (30154002) -------------------------------------------------------------------------------------

const MARIONETTE: &str = "On the table,$R;a half-broken marionette$R;is carelessly placed......$R;$PI tried touching the marionette......$R;";

/// The paralysis scene both marionette visits share.
fn frozen_by_marionette(ctx: &mut ScriptCtx) -> ScriptResult {
    inner(ctx, "I can't move my body!$R;")?;
    ctx.play_sound(2410, false, 60, 50)?;
    ctx.wait(990)?;
    ctx.play_sound(2424, false, 60, 50)?;
    inner(ctx, "Is something outside the door!?$R;")?;
    ctx.play_sound(2410, false, 80, 50)?;
    ctx.wait(1980)?;
    ctx.play_sound(2424, false, 80, 50)?;
    inner(ctx, "I can hear a voice from outside......$R;")?;
    ctx.play_sound(2444, false, 50, 255)
}

/// Puppet (18000065), Room of Fear (map 30154002): the girl's voice points to the clock key, and on the second run
/// tells her story.
pub const PUPPET: EventDef = event_def(18000065, "Script.M30154002.S18000065", EventKind::Npc, puppet);

fn puppet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Obake::SecondRun)? {
            if has(ctx, Obake::PuppetChecked2)? {
                return inner(ctx, "Anyway$R;let me investigate everything......$R;");
            }
            ctx.play_sound(2446, false, 100, 50)?;
            inner(ctx, MARIONETTE)?;
            ctx.play_sound(2236, false, 100, 50)?;
            frozen_by_marionette(ctx)?;
            inner(ctx, "Hehehe......$R;Hehehehe......$R;$PI can hear something$R;echoing directly$R;in my head......$R;")?;
            ctx.play_sound(2446, false, 100, 50)?;
            ctx.say_npc_t(0, 0, "That doll is$R;MY doll.$R;That doll was bought$R;by my big sister.$R;$PI cherished it so much.$R;$PEvery day, every day.$R;", GIRL)?;
            ctx.say_npc_t(0, 0, "Every day, every day, every day, every day, every day$R;every day, every day, every day, every day, every day$R;every day, every day, every day, every day, every day.$R;$PI cherished it so much.$R;I'd take the doll$R;and slam it against the wall.$R;I'd boil the doll.$R;$PThe doll surely$R;must be filled with$R;happy memories too.$R;", GIRL)?;
            inner(ctx, "Looking carefully,$R;the doll's surface$R;had countless scars$R;and signs of being$R;broken and repaired.$R;")?;
            ctx.play_sound(2443, false, 100, 50)?;
            ctx.say_npc_t(0, 0, "On that day too,$R;I cherished the doll so much.$R;But, my big sister$R;damaged the doll.$R;$PI hated my$R;big sister.$R;$PSo, so, so much.$R;So, so, so much.$R;So, so, so much.$R;", GIRL)?;
            ctx.play_sound(2236, false, 100, 50)?;
            ctx.say_npc_t(0, 0, "So I did it.$R;I decided to cherish my$R;big sister too.$R;", GIRL)?;
            ctx.say_npc_t(0, 0, "Of course, myself as well.$R;", GIRL)?;
            ctx.play_sound(2444, false, 50, 255)?;
            ctx.say_npc_t(0, 0, "Ahahahahahahahaha$R;hahahahahahahahaha!$R;$PHehe......$R;Look at my picture.$R;Investigate the deep, deep,$R;endlessly dark hole$R;that's gaping open.$R;Once you've investigated everything$R;come to the basement.$R;", GIRL)?;
            return set(ctx, Obake::PuppetChecked2, true);
        }
        if has(ctx, Obake::PuppetChecked)? {
            return ctx.say_npc_t(0, 0, "(Anyway, let me$R;go to the basement......)$R;", "?");
        }
        inner(ctx, MARIONETTE)?;
        ctx.play_sound(2236, false, 100, 50)?;
        frozen_by_marionette(ctx)?;
        ctx.say_npc_t(0, 0, "Find the key......$R;$PThe key......$R;$PI hid it in a dark,$R;deep place......$R;$PUnder the box that ticks the time.$R;$PWith that key,$R;you can keep the door$R;open......$R;", "?")?;
        ctx.play_sound(2234, false, 100, 50)?;
        ctx.say_npc_t(0, 0, "OTHERWISE$R;YOU'LL NEVER$R;GET OUT OF HERE.$R;", "?")?;
        ctx.say_npc_t(0, 0, "(A dark, deep place?$R;Could it be the basement or something......)$R;", "?")?;
        set(ctx, Obake::PuppetChecked, true)
    })
}

// ---- Secret Room (50049000) --------------------------------------------------------------------------------------

/// The search lines both paralysis scenes share.
fn girl_searching(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Hehe......$R;", GIRL)?;
    ctx.play_sound(2424, false, 60, 50)?;
    ctx.say_t(131, "Hehehe......$R;", GIRL)?;
    ctx.say_t(131, "It's not here...$R;$PI'm searching for it$R;but it's nowhere to be found......$R;", GIRL)?;
    ctx.play_sound(2424, false, 80, 50)?;
    ctx.say_t(131, "My big sister$R;is gone too.$R;She's not here......$R;", GIRL)
}

/// Four rising paralysis sounds, 1980 ms apart.
fn rising_paralysis(ctx: &mut ScriptCtx, steps: [(u32, u8); 4]) -> ScriptResult {
    for (volume, balance) in steps {
        ctx.play_sound(2410, false, volume, balance)?;
        ctx.wait(1980)?;
    }
    Ok(())
}

/// Young Girl (18000052), Secret Room (map 50049000): scares the PC out on the first run, and on the second run takes
/// back her black orb, finishes the house and sends the PC outside.
pub const GIRL_EVENT: EventDef = event_def(18000052, "Script.M50049000.S18000052", EventKind::Npc, girl);

fn girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the girl answers only inside the secret room, so the id is no free warp or house progress (the
        // flags she sets unlock the exit gifts) from anywhere else
        if ctx.pc_mut(|pc| pc.map_id)? != SECRET_ROOM {
            return Ok(());
        }
        if has(ctx, Obake::SecondRun)? {
            if has(ctx, Obake::MetGirl)? {
                ctx.say_t(131, "You came again......?$R;", GIRL)?;
                me(ctx, "That's right.$R;This belongs to you, doesn't it?$R;$PI showed her the black orb.$R;$PThe young girl seemed surprised$R;and froze, staying silent......$R;")?;
                me(ctx, "Why on earth$R;are you here?$R;")?;
                ctx.say_t(131, "I have no eyes.$R;That's why I've been$R;searching all this time......$R;$PMy big sister also$R;went somewhere.$R;I don't know where she is.$R;", GIRL)?;
                me(ctx, "Is the 'big sister'$R;you mention this person?$R;$PI took out a picture$R;depicting a quiet-looking woman.$R;")?;
                ctx.play_sound(2684, false, 100, 50)?;
                ctx.show_effect_on(18000052, 8028)?;
                me(ctx, "When I held the picture$R;in front of the young girl,$R;the picture emitted a soft glow.$R;$PPerhaps sensing it,$R;the young girl looked greatly surprised.$R;")?;
                me(ctx, "So it really was so.$R;Your big sister was$R;rescued when the house$R;you lived in collapsed,$R;and lived happily far away.$R;$PAnd I'll return this to you too.$R;$PI handed the black orb$R;to the young girl.$R;")?;
                ctx.play_sound(2684, false, 100, 50)?;
                ctx.show_effect_on(18000052, 8028)?;
                me(ctx, "The young girl held$R;the black orb tightly.$R;$PSoon her eyes opened,$R;and gentle pupils$R;gazed this way.$R;")?;
                ctx.say_t(131, "Thank you.$R;I had been searching for$R;this for so long.$R;$P......$R;$PAnd, my big sister$R;was safe after all.$R;$PWhen I was in this room,$R;the house collapsed.$R;It was scary. At that time,$R;I also lost my eyes.$R;$PEver since then, I kept$R;searching for my big sister$R;and my eyes.$R;$PThinking my big sister might$R;also be trapped$R;somewhere.$R;$PFor years and years.$R;$PThen I noticed$R;a new house had been$R;built on top of$R;this room.$R;$PI wandered there$R;as well.$R;Wandering and wandering......$R;$PAnd at some point,$R;perhaps I had become$R;a being that just$R;wandered searching for$R;my big sister and$R;my eyes.$R;", GIRL)?;
                ctx.say_t(131, "You said it earlier, didn't you.$R;'She lived far away'......$R;Was my big sister$R;happy?$R;", GIRL)?;
                me(ctx, "She seemed very happy.$R;But she also had regrets.$R;That she couldn't save her little sister.$R;She apparently said it until the end.$R;$PThe young girl smiled brightly.$R;That smile had no trace$R;of how she looked while$R;wandering that mansion,$R;it was a very gentle smile.$R;")?;
                ctx.play_sound(2684, false, 100, 50)?;
                ctx.show_effect_on(18000052, 5116)?;
                me(ctx, "Yes!$R;She's surely waiting for you!$R;")?;
                ctx.say_t(131, "Hehe......$R;That's right.$R;My big sister was$R;such a kind person.$R;$POh yes.$R;I've prepared a small token$R;of thanks for you.$R;This is my expression of gratitude.$R;A gem with happy memories$R;sealed inside.$R;", GIRL)?;
                ctx.say_t(131, "Please go talk to$R;the person with the strange mask$R;standing outside.$R;", GIRL)?;
                ctx.play_sound(2687, false, 100, 50)?;
                ctx.show_effect_on(18000052, 7120)?;
                ctx.say_t(131, "Goodbye.$R;Thank you$R;so very much......$R;", GIRL)?;
                set(ctx, Obake::Completed, true)?;
                return ctx.warp(10023000, 178, 100);
            }
            me(ctx, "My body suddenly went numb$R;as if paralyzed and$R;I couldn't move!$R;")?;
            rising_paralysis(ctx, [(50, 10), (60, 20), (80, 30), (100, 50)])?;
            girl_searching(ctx)?;
            ctx.play_sound(2554, false, 100, 50)?;
            me(ctx, "Voice...... I can't make$R;a sound...... huh?$R;$PThe pressure feels weaker$R;than before......$R;$PThe black orb I picked up$R;earlier is glowing......?$R;")?;
            me(ctx, "Wait!$R;")?;
            ctx.say_t(131, "......$R;", GIRL)?;
            me(ctx, "(The young girl's movement$R;stopped......)$R;$PWho are you?$R;")?;
            ctx.say_t(131, "I don't know.$R;", GIRL)?;
            me(ctx, "Is this what you're searching for?$R;$PI showed her the black orb$R;I had in my hand.$R;$PThe young girl in front of me$R;silently lowered her gaze.$R;$P(So this is it after all?)$R;$P(The young girl in front of me$R;is silent......$R;Maybe it's safe to talk$R;to her now)$R;$PWho on earth are you?$R;")?;
            ctx.say_t(131, "Why are you$R;carrying that?$R;", GIRL)?;
            me(ctx, "I picked it up.$R;$P......$R;$PCould you possibly be$R;one of the sisters who lived here?$R;The younger sister's name$R;was 'Eris Lily',$R;does that name ring any bells?$R;")?;
            ctx.say_t(131, "......I have a memory$R;of that name......$R;$P......My name is$R;Eris......?$R;", GIRL)?;
            me(ctx, "(So it really is......)$R;")?;
            ctx.say_t(131, "Get out.$R;", GIRL)?;
            me(ctx, "Huh?$R;")?;
            ctx.say_t(131, "Get out!$R;", GIRL)?;
            ctx.play_sound(2231, false, 100, 50)?;
            me(ctx, "Whoa!$R;")?;
            ctx.play_sound(2231, false, 100, 50)?;
            ctx.show_effect_on(18000052, 5013)?;
            ctx.wait(990)?;
            set(ctx, Obake::MetGirl, true)?;
            return ctx.warp(20117001, 7, 3);
        }
        me(ctx, "(My body suddenly went numb$R;as if paralyzed and I couldn't move!)$R;")?;
        rising_paralysis(ctx, [(70, 50), (80, 10), (90, 90), (100, 50)])?;
        girl_searching(ctx)?;
        me(ctx, "(I can't make a sound......)$R;")?;
        ctx.play_sound(2420, false, 80, 50)?;
        ctx.say_t(131, "I've been searching all this time, but it's not there.$R;$PAll this time.$R;$PAll, all, all this time.$R;$PAll, all, all,$R;all, all, all this time.$R;$PAll, all, all this time.$R;All, all, all this time.$R;All, all, all this time.$R;All, all, all this time.$R;All, all, all this time.$R;", GIRL)?;
        ctx.say_t(131, "Hehehe......$R;But it's okay, I've$R;found a replacement.$R;", GIRL)?;
        rising_paralysis(ctx, [(50, 10), (60, 20), (80, 30), (100, 50)])?;
        ctx.say_t(131, "Big sister,$R;don't worry.$R;$PThis person$R;will give me a replacement$R;so it's okay now.$R;", GIRL)?;
        ctx.play_sound(2448, false, 100, 50)?;
        ctx.say_t(131, "......Hey?$R;Give it to me?$R;", GIRL)?;
        ctx.play_sound(2448, false, 100, 50)?;
        ctx.say_t(131, "Give it to me.$R;$PI want that.$R;", GIRL)?;
        me(ctx, "(I can finally make$R;a sound again......)$R;$PW-what do you want......?$R;$P(When I noticed,$R;the young girl's face was right in front of me)$R;$P(The young girl slowly opened$R;her eyelids)$R;")?;
        ctx.play_sound(2236, false, 100, 50)?;
        me(ctx, "......!!$R;$PWhat the$R;Inside the young girl's eyelids$R;is hollow!!$R;She has no eyes!!$R;")?;
        ctx.play_sound(2446, false, 100, 50)?;
        me(ctx, "(Unable to bear the$R;suffocating pressure,$R;I ended up asking$R;one more time)$R;$P......What do you want......?$R;")?;
        ctx.say_t(131, "I'm telling you......$R;$PGive it to me......$R;", GIRL)?;
        ctx.play_sound(3261, false, 70, 50)?;
        ctx.play_sound(2234, false, 100, 50)?;
        ctx.say_t(131, "YOUR EYEBALLS!$R;", GIRL)?;
        set(ctx, Obake::FirstRun, true)?;
        ctx.warp(10023000, 177, 101)
    })
}

// ---- Corridor (50050000) -----------------------------------------------------------------------------------------

/// Corridor spot (18000059), Corridor (map 50050000): no dialog.
pub const CORRIDOR_59: EventDef = event_def(18000059, "Script.M50050000.S18000059", EventKind::Npc, nothing);

/// Corridor spot (18000061), Corridor (map 50050000): no dialog.
pub const CORRIDOR_61: EventDef = event_def(18000061, "Script.M50050000.S18000061", EventKind::Npc, nothing);

/// Corridor spot (18000060), Corridor (map 50050000): no dialog.
pub const CORRIDOR_60: EventDef = event_def(18000060, "Script.M50050000.S18000060", EventKind::Npc, nothing);

const OLD_CLOCK_LOOK: &str = "It's an old clock.$R;......$R;On the wood grain,$R;something like blood is visible.$R;$PMaybe it's just my imagination,$R;but it looks like a person's face.$R;";

/// Old Clock (18000053), Corridor (map 50050000): hides the switch key, and on the second run shows the girl's room
/// through a hole in the wall.
pub const OLD_CLOCK: EventDef = event_def(18000053, "Script.M50050000.S18000053", EventKind::Npc, old_clock);

fn old_clock(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Obake::SecondRun)? {
            if has(ctx, Obake::DoorOpened2)? {
                return inner(ctx, "Anyway,$R;let me investigate everything......$R;");
            }
            if has(ctx, Obake::PuppetChecked2)? {
                me(ctx, OLD_CLOCK_LOOK)?;
                ctx.play_sound(2554, false, 100, 50)?;
                me(ctx, "It was hidden in the clock's shadow$R;and hard to see, but$R;there's something like a hole in the wall.$R;$PWhat could be$R;beyond it?$R;$PIt's a very small hole.$R;$PI tried peeking through......$R;")?;
                ctx.play_sound(2514, false, 100, 50)?;
                me(ctx, "I can see something quite far back.$R;That is......$R;")?;
                ctx.play_sound(2554, false, 100, 50)?;
                me(ctx, "I can see a dim room beyond this.$R;")?;
                ctx.play_sound(2236, false, 100, 50)?;
                me(ctx, "In the middle of the room,$R;I can see that young girl.$R;")?;
                ctx.say_npc_t(0, 65535, "It's not here......$R;It's nowhere......$R;", GIRL)?;
                me(ctx, "So she really is$R;searching for something?$R;What on earth is she$R;searching for......$R;")?;
                ctx.play_sound(2443, false, 100, 50)?;
                ctx.say_npc_t(0, 65535, "Hehe......$R;Ahaha......$R;", GIRL)?;
                ctx.play_sound(2236, false, 100, 50)?;
                ctx.play_sound(2445, false, 100, 50)?;
                ctx.say_npc_t(0, 65535, "(The young girl is$R;facing this way!)$R;", GIRL)?;
                ctx.say_npc_t(0, 65535, "FOUND YOU......$R;$PFOUND YOU......$R;$PFOUND YOU......$R;AHAHAHAHAHAHAHA!$R;", GIRL)?;
                me(ctx, "Whoaaaa!$R;$PI hurriedly pulled my body$R;away from the hole.$R;$P(Did that room with the$R;young girl really exist......)$R;$P(......$R;Let me head toward the exit.$R;Like before, maybe I can$R;reach the room with that young girl)$R;")?;
                return set(ctx, Obake::DoorOpened2, true);
            }
            return me(ctx, OLD_CLOCK_LOOK);
        }
        if has(ctx, Obake::PuppetChecked)? {
            me(ctx, "(It's an old clock......)$R;$PThe rough wood grain looks eerie.$R;I can see something glowing inside.$R;Maybe it's just my imagination,$R;but I feel like I can hear$R;rustling sounds$R;from inside the clock.$R;")?;
            ctx.play_sound(2554, false, 100, 50)?;
            me(ctx, "(Looking carefully,$R;it looks like a key)$R;$P(I tried reaching in)$R;$PMy body can't move!$R;")?;
            ctx.play_sound(2410, false, 60, 20)?;
            ctx.wait(1980)?;
            ctx.play_sound(2410, false, 80, 30)?;
            ctx.wait(1980)?;
            ctx.play_sound(2410, false, 100, 50)?;
            ctx.wait(1980)?;
            me(ctx, "......S-something.$R;$PThe presence of someone$R;is approaching from behind!$R;")?;
            ctx.say_npc_t(0, 65535, "Hehe......$R;", "?")?;
            ctx.play_sound(2443, false, 100, 50)?;
            ctx.say_npc_t(0, 65535, "AHAHAHAHAHAHAHAHAHAHA!$R;", "?")?;
            ctx.play_sound(2554, false, 100, 50)?;
            me(ctx, "Got the 'key'!$R;$P(What was that$R;voice just now......)$R;")?;
            return set(ctx, Obake::GotKey, true);
        }
        me(ctx, "(It's an old clock......$R;Maybe it's just my imagination,$R;but I feel like I can hear$R;rustling sounds$R;from inside the clock)$R;")
    })
}

// ---- Uptown (10023000) -------------------------------------------------------------------------------------------

/// Mystery Squad Member Greedy (18000005), Uptown (map 10023000): sends the PC to the haunted house's
/// waiting room.
pub const GREEDY_EVENT: EventDef = event_def(18000005, "Script.M10023000.S18000005", EventKind::Npc, greedy);

fn greedy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(122, "Wooooooooooo!$R;The Mystery Squad's $R;\"Haunted House\" is now open!$R;", GREEDY)?;
        ctx.say_t(122, "If you'd like, why not enjoy$R;the cool summer thrill$R;at our \"Haunted House\"?$R;It'll be a chilling$R;experience!$R;", GREEDY)?;
        if ctx.select("Go to the haunted house?", "", &["Go", "Don't go"]).await? == 1 {
            ctx.say_t(122, "Have fun!$R;When you go inside,$R;Mystery Squad Member Krim$R;will be there,$R;please talk to him!$R;", GREEDY)?;
            ctx.warp(30091006, 6, 14)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    KRIM_EVENT,
    TORN_PAINTING,
    SISTERS_PAINTING,
    SWITCH,
    PUPPET,
    GIRL_EVENT,
    CORRIDOR_59,
    CORRIDOR_61,
    CORRIDOR_60,
    OLD_CLOCK,
    GREEDY_EVENT,
];
