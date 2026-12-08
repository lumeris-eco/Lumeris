//! Card Lab NPCs (Dr. Genya, her butler and Wrecker Bakia) and the El Ciel (Upper Level) NPCs: Collector Michel and
//! the silent soldiers, message boards and townsfolk.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Iris_1;

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// A Main Story NPC: the scene for the PC's progress, else the click only ends the dialog.
fn main_story_or_nothing(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        lumeris_scripts_quests::main_story::hook(ctx).await?;
        Ok(())
    })
}

// ---- Card Lab: Dr. Genya (11001972) --------------------------------------------------------------------------------

const GENYA: &str = "Dr. Genya";
const GENYA_NPC: u32 = 11001972;
const CARD_HOLDER: u32 = 31163400;
const CARD_HOLDER_PRICE: i64 = 10000;
const WHAT: &str = "What will you do?";

/// Dr. Genya (11001972), Card Lab (map 30166000): Iris Card introduction, material shops, lore talks and the card
/// holder (free once, then 10000 gold).
pub const DR_GENYA: EventDef = event_def(
    11001972,
    "Script.M30166000.S11001972",
    EventKind::Npc,
    dr_genya,
);

fn dr_genya(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (met, step2) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Iris_1::MetDoctor),
                pc.c_mask.test_flag(Iris_1::DoctorStep2),
            )
        })?;
        if !met {
            return genya_first_talk(ctx);
        }
        if !step2 {
            return genya_explain_again(ctx).await;
        }
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            131,
            &format!("Ah......$R;Um......$R;{name}......$R;Thank you for your hard work......$R;What can I do......for you?$R;"),
            GENYA,
        )?;
        let opts = [
            "I'd like some......materials",
            "......I'd like to hear a story",
            "I'd like to store cards",
            "Nothing in particular......",
        ];
        match ctx.select(WHAT, "", &opts).await? {
            1 => genya_materials(ctx).await,
            2 => genya_story(ctx).await,
            3 => genya_card_holder(ctx).await,
            4 => ctx.say_t(131, "Ah......yes$R;......I'm sorry......$R;", GENYA),
            _ => Ok(()),
        }
    })
}

async fn genya_materials(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select(
            WHAT,
            "",
            &["Listen to the explanation", "Purchase materials"],
        )
        .await?
    {
        1 => {
            ctx.say_t(131, "Materials come in 'primary materials' and$R;'secondary materials.'$R;Primary materials are essentially raw materials$R;extracted directly from the rainbow's power.$R;$PAh......the 'rainbow's power' is$R;just a tentative name we use.$R;It's hard to explain in detail, but$R;I can guarantee that it actually works.$R;$PPrimary materials are relatively inexpensive,$R;but you'll need to either ask someone or do it$R;yourself to process them into secondary materials,$R;so it takes some effort.$R;", GENYA)?;
            ctx.say_t(131, "By processing primary materials,$R;secondary materials are refined.$R;$DIRainbow Stone$CD becomes $DIHeart Stone$CD,$R;$DIRainbow Branch$CD becomes $DIMemory Box$CD,$R;$DIRainbow Water$CD becomes $DIIris Liquid$CD.$R;$PHigher-grade items require more powerful$R;materials for processing.$R;Materials marked 'Large' are the second tier,$R;and those marked 'True' are$R;the most powerful materials.$R;", GENYA)?;
            ctx.say_t(131, "This applies to both primary and secondary$R;materials in the same way.$R;It's clearly established that 'Large' is the middle tier,$R;and 'True' is the strongest.$R;$RBy processing secondary materials,$R;you can refine the Crystal of Thought, which is$R;needed to expand slots.$R;$PUsing this crystal, you can$R;increase the number of slots on equipment$R;for attaching Iris Cards.$R;", GENYA)?;
            ctx.say_t(131, "......That said, it doesn't always succeed$R;in expanding slots.$R;This processing is like giving a temporary heart$R;to equipment that originally has no heart.$R;$PDid you know that giving a heart to a Marionette$R;turns it into a Golem?$R;This technique works the same way,$R;by giving the equipment a heart,$R;the equipment can hold thoughts.$R;", GENYA)
        }
        2 => match ctx
            .select(
                "Which materials will you choose?",
                "",
                &["'Primary Materials'", "'Secondary Materials'"],
            )
            .await?
        {
            1 => ctx.open_shop_buy(270).await,
            2 => ctx.open_shop_buy(271).await,
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

async fn genya_story(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = [
        "Who are you?",
        "What is this research lab?",
        "What are Iris Cards?",
        "What is the research on the power of thoughts?",
        "About the history of this research",
        "What is card assembly?",
    ];
    match ctx.select(WHAT, "", &opts).await? {
        1 => {
            ctx.show_effect_on(GENYA_NPC, 4506)?;
            ctx.say_t(131, "......!$R;$P......I-I'm sorry......$R;I-I haven't told you yet, have I.$R;I'm Genya......$R;I'm the chief researcher of this lab,$R;and the only staff member......here.$R;$PThere aren't many people$R;researching this field......$R;I'm still inexperienced, but......$R;I'm doing my best.$R;", GENYA)?;
            ctx.say_npc_t(
                0,
                0,
                "Were you originally researching$R;Iris Cards?$R;",
                " ",
            )?;
            ctx.say_t(131, "......Ah, I'm sorry......$R;Not exactly......$R;I was originally researching$R;the workings of the human heart, but......$R;$PWhen the Iris Report was discovered,$R;Dr. Quark, who was investigating the report,$R;asked for my cooperation,$R;......and while I was helping$R;......before I knew it, I had become$R;a specialist researcher......$R;", GENYA)?;
            ctx.say_t(131, "Um......er......$R;I'm sorry......$R;for these somewhat haphazard circumstances......$R;", GENYA)
        }
        2 => {
            ctx.say_t(131, "......This research lab is hidden$R;underground in Acropolis.$R;Our purpose is to research the 'Iris Report,'$R;a document from the era of the Resource War$R;recently excavated at the Electelle Lab,$R;and to spread its findings to the world......$R;", GENYA)?;
            ctx.say_t(131, "We receive some support from$R;Guild Motomiya, but we are not officially$R;recognized by the guild.$R;$PAs I mentioned before, our aim is$R;to make sure no single nation can monopolize$R;this technology, by spreading awareness$R;and use of it to as many people$R;as possible while we still can.$R;", GENYA)?;
            ctx.say_t(131, "That's why we still don't have an official name......$R;We're not researching Iris Cards specifically;$R;rather, the use of Iris Cards is just a result$R;of our research, but Bakia and the others$R;have started calling this place$R;the Card Lab......$R;", GENYA)?;
            ctx.say_t(131, "Since the Acronia Underground Research Lab$R;is generally called the Electelle Laboratory,$R;we ended up with a name$R;that matches that.$R;$PIt is close to that one, in a sense, but$R;we can't cause them any trouble......$R;Um......please don't think we're$R;doing the same research......$R;", GENYA)
        }
        3 => {
            ctx.say_t(131, "It's the 'power of thoughts' scattered throughout the world$R;solidified into a thin plate-like form......$R;I think that's the closest description.$R;$POriginally, in this world, there are cases$R;where the power of thoughts becomes matter.$R;It's quite rare, though......$R;$PIn an Acropolis fairy tale, there's a saying$R;that memories of important people or events$R;will someday return to you$R;as beautiful stars.$R;", GENYA)?;
            ctx.say_t(131, "On the ruin island of Maimai,$R;there are masks that inherit the hearts of generations,$R;and a clan that protects them......$R;There are stories like that.$R;$PIn this way, even though usually invisible,$R;the 'feelings of caring for someone'$R;actually take form and exist-$R;though we can't get definite proof,$R;this idea exists in rumors and fairy tales.$R;", GENYA)?;
            ctx.say_t(131, "Please think of Iris Cards$R;as the crystallization of that power of thoughts.$R;Just as water turns to ice in the cold,$R;we discovered that the power of thoughts$R;can take a plate-or rather, a card-like form$R;under certain conditions.$R;$PBut even though they are called cards,$R;they're still in an unstable state.$R;If not properly stored, like ice melting,$R;the cards will eventually disappear$R;before you know it.$R;", GENYA)?;
            ctx.say_t(131, "When stored in a warehouse, there isn't much$R;of a problem, but......$R;when attached to equipment for use,$R;they often disappear.$R;$PTo prevent the Iris Cards attached to$R;equipment from disappearing, we need to$R;lock the slots so the cards don't$R;fall out of the equipment.$R;", GENYA)?;
            ctx.say_t(131, "We currently call this locking process$R;Slot Lock.$R;$RPerforming the slot lock is easy enough,$R;but......$R;......once locked,$R;the Iris Card......$R;cannot be......removed.$R;......please......be careful.$R;", GENYA)
        }
        4 => {
            ctx.say_t(131, "Have you......$R;ever cared for someone......$R;or kept thinking deeply......$R;or worrying about something?$R;$PThe power of thoughts......$R;yes, the power of thoughts is$R;the feelings of caring for 'someone' or 'something,'$R;constantly produced by people's hearts.$R;", GENYA)?;
            ctx.say_t(131, "Originally, those thoughts$R;cannot be touched by hand.$R;But just because we can't touch them$R;doesn't mean those thoughts don't exist-$R;no one would say that.$R;$PCaring for someone,$R;wanting to protect someone,$R;wanting to defeat someone,$R;wanting to accomplish something.$R;These movements of the heart cannot$R;be measured in the physical world.$R;", GENYA)?;
            ctx.say_t(131, "But those feelings actually$R;affect outcomes.$R;We say it's just our imagination, or$R;just a state of mind......but the truth is,$R;everyone vaguely senses that$R;depending on one's state of mind,$R;some kind of change......$R;some kind of effect occurs.$R;", GENYA)?;
            ctx.say_t(131, "For example......crops carefully grown$R;by farmers and crops that grow by chance$R;from discarded seeds differ in size$R;and quality of taste......$R;That's one such example.$R;$PIt may be just our imagination, but$R;sometimes results emerge that aren't$R;just imagination.$R;What causes such phenomena is$R;the power of thoughts.$R;......Though it's still partly hypothetical.$R;", GENYA)
        }
        5 => {
            ctx.say_t(131, "Long ago, when there were several$R;great kingdoms in Acronia.$R;The nations of Emil were at war with each other.$R;$PThere was a nation said to have advanced technology,$R;and a great country called the Acronia Kingdom$R;centered around Acropolis.$R;", GENYA)?;
            ctx.say_t(131, "The wars that broke out over the world's$R;remaining resources were called the Resource Wars$R;at that time.$R;$PFrom what I've seen in the records,$R;during these wars, contact with the worlds$R;of Titania and Dominion......$R;......in the early days, in the form of conflict......$R;appears to have begun.$R;", GENYA)?;
            ctx.say_t(131, "Seeking the resources of new worlds,$R;structures called the tower reaching the heavens$R;or the corridor delving deep into the earth$R;are believed to have been constructed,$R;marking the beginning of all this.$R;$PWhether these structures still exist,$R;are different ones, or are the same ones,$R;we don't know now......$R;This isn't my area of research,$R;so I don't know the details.$R;", GENYA)?;
            ctx.say_t(131, "Returning to the topic, the research$R;into the power of thoughts seems to have begun$R;in the era of the Resource Wars.$R;The one conducting the research was Dr. Iris.$R;$POnly that she was a woman from the Northern region$R;is recorded.$R;", GENYA)?;
            ctx.say_t(131, "Dr. Iris's research was expected$R;to be a new energy source for war.$R;Originally, the war started because resources$R;were running out, but for the war,$R;research into new resources was conducted.$R;It's sad......$R;$POnce it was found that the power of thoughts$R;couldn't be used as a power source for$R;machines or weapons, the research was frozen.$R;I suppose budgets weren't given for research$R;that wasn't useful for war.$R;", GENYA)?;
            ctx.say_t(131, "However, in the late period of the Resource Wars,$R;the research was resumed.$R;The records contain words like 'to oppose$R;the heartless enemy,'$R;but what this refers to is$R;still unknown......$R;$PIn any case, the research resumed.$R;Dr. Iris was a so-called genius, it seems,$R;with knowledge of Marionette research,$R;machine research, and magic combined,$R;showing involvement in many fields.$R;", GENYA)?;
            ctx.say_t(131, "What was being researched there$R;can be broadly divided into three areas.$R;Materializing the power of thoughts,$R;using the power of thoughts as fuel,$R;and imbuing matter with the power of thoughts.$R;$PThe first only had the theory completed$R;but no experiments were conducted.$R;The second was discarded early,$R;perhaps because it was found impossible.$R;The third was nearly complete at that time,$R;and is what was put to practical use$R;in this research lab.$R;", GENYA)?;
            ctx.say_t(131, "The materialization of the power of thoughts$R;now has the same meaning as$R;the materialization of Iris Cards.$R;Other examples haven't been confirmed yet.$R;$PThis is still speculation, but if$R;the power of thoughts is very strong,$R;I think it might be possible to create$R;something out of nothing.$R;$PFor example......ghosts are perhaps$R;the lingering thoughts of someone$R;left behind in a place$R;-couldn't we think of them that way?$R;", GENYA)?;
            ctx.say_t(131, "I've drifted off topic.$R;Imbuing the power of thoughts means$R;giving a heart to objects that don't have one,$R;I think that's what to think of it as.$R;$PIn meaning, it's similar to$R;possessing a Marionette or imbuing equipment.$R;Just the target is different.$R;$PWhen you possess a Marionette,$R;your heart enters the vessel of the Marionette,$R;that's what it means.$R;", GENYA)
        }
        6 => {
            ctx.say_t(131, "......Ah, yes......$R;The Iris Card created from gathered$R;power of thoughts is both matter$R;and non-matter at the same time......$R;$PAh, no, sorry.$R;I'll skip the detailed explanation, but......$R;Iris Cards can be combined,$R;multiple cards into one.$R;$PThis comes with conditions.$R;First, only the same type of Iris Card$R;can be combined.$R;If they're Pururu Cards, you need$R;to gather only those.$R;", GENYA)?;
            ctx.say_t(131, "Yes, this is the work of refining$R;the same kind of power of thoughts$R;into a single card.$R;$POr we could express it as the purity$R;of the power of thoughts increasing.$R;$PUsually, the original power that$R;the Iris Card has becomes stronger,$R;but......perhaps a new power can$R;manifest as well.$R;$PWe currently call this$R;card assembly.$R;", GENYA)?;
            ctx.say_t(131, "First, you create a card by$R;combining 10 Iris Cards.$R;We currently call this first-stage card$R;'Rank 1.'$R;$PUsing 2 Rank 1 cards,$R;you can create a new card.$R;We call this 'Rank 2.'$R;Similarly, 2 Rank 2 cards make Rank 3,$R;and 2 Rank 3 cards make Rank 4.$R;$PIn theory, Rank 4 should be$R;the maximum......$R;Even so, I think it should produce$R;an extremely powerful effect.$R;", GENYA)?;
            ctx.say_t(
                131,
                "Just hearing this, it sounds like$R;a really good thing, but......$R;",
                GENYA,
            )?;
            ctx.say_npc_t(0, 131, "Ah, I'm guessing it's......$R;", " ")?;
            ctx.show_effect(4506)?;
            ctx.say_t(131, "Yes......$R;$POriginally, they're fragile things,$R;and during refinement and combination$R;they often break......$R;or rather......um, I'm not good at it......$R;I know how, but I haven't$R;done it once myself......$R;", GENYA)?;
            ctx.say_t(131, "If it's Korchika, it might go reasonably well......$R;$PI understand the theory, but$R;I'm not very good with my hands.$R;Adventurers with high item refining skills$R;would do a better job at the actual$R;assembly......$R;$PI'm sorry, I'm bad at things like$R;cooking and sewing too......$R;", GENYA)
        }
        _ => Ok(()),
    }
}

async fn genya_card_holder(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Iris_1::GotCardPack))? {
        ctx.say_t(131, "......eh......yes.$R;Don't you have one......$R;I-I'm sorry.$R;If you need one, I can give you another,$R;but the second one would cost......$R;It costs 10000 gold,$R;is that all right......?$R;", GENYA)?;
        if ctx
            .select("Buy a card holder?", "", &["Buy", "Don't buy"])
            .await?
            != 1
        {
            // security: the free holder is given only once; declining a paid one ends the talk instead of handing
            // out another free holder.
            return Ok(());
        }
        // the gold is read and taken in one step after the menu
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.gold() >= CARD_HOLDER_PRICE;
            if ok {
                pc.set_gold(pc.gold() - CARD_HOLDER_PRICE);
            }
            ok
        })?;
        if !paid {
            return ctx.say_t(131, "Ah......$R;Not enough money......$R;", GENYA);
        }
        // gift: paid with the 10000 gold taken above
        return ctx.give_item(CARD_HOLDER, 1, 0, 0);
    }
    ctx.say_t(131, "Ah......yes.$R;Iris Cards are mysterious things-$R;they have substance and yet don't.$R;Because of this, although they can be put$R;in storage, there is a special$R;storage tool......$R;", GENYA)?;
    ctx.say_t(131, "This is a book that Hallelujah, who serves$R;as our butler, brought us......$R;this book has been specially treated,$R;and Iris Cards can be$R;stored within it.$R;$PIt's a bit large in size, so$R;you can't carry it around to use$R;all the time......$R;Please leave it in the airship garden.$R;", GENYA)?;
    ctx.say_t(131, "This book is, in a way, a mirror$R;that reflects the heart.$R;Even if you receive this book from someone else,$R;you cannot see or take out$R;the Iris Cards they own.$R;$PNo matter what, only the Iris Cards$R;you yourself own can be seen$R;or taken out, it seems.$R;", GENYA)?;
    ctx.say_t(
        131,
        "Since this is a special occasion,$R;let me give you one.$R;",
        GENYA,
    )?;
    ctx.play_sound(2030, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Received 'Card Holder'.$R;", " ")?;
    // gift: the first holder is free once per character; `GotCardPack` is set right after in the same step
    ctx.give_item(CARD_HOLDER, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Iris_1::GotCardPack, true))
}

async fn genya_explain_again(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "Then......let me explain again.$R;Is that all right......?$R;",
        GENYA,
    )?;
    match ctx
        .select(
            "Will you listen to the explanation?",
            "",
            &["Yes, please!", "No, thanks"],
        )
        .await?
    {
        1 => {
            ctx.say_t(131, "Thank you......$R;$PFirst......$R;$PFirst, let me explain the practical part-$R;how it can be used.$R;", GENYA)?;
            ctx.say_npc_t(
                0,
                0,
                "(She becomes a different person when explaining......)$R;",
                " ",
            )?;
            ctx.say_t(131, "As I mentioned, this research lab$R;researches the power of thoughts.$R;The fruit of that research is$R;$DHIris Cards$CD.$R;$PIt would be easier to understand if I said$R;we gather the power of thoughts that fills the world,$R;and crystallize it into card form.$R;We call those crystallizations of$R;the power of thoughts Iris Cards.$R;", GENYA)?;
            ctx.say_t(131, "By itself, an Iris Card is just$R;an ordinary card.$R;Using a certain method, equipment can be$R;processed to make Iris Cards attachable.$R;$PThis certain method is, you could say,$R;communicating with the equipment,$R;or giving the equipment a heart.$R;I'll explain in detail later if needed,$R;but Korchika knows how to do it.$R;", GENYA)?;
            ctx.say_t(131, "Once you can attach cards,$R;you insert the Iris Cards there.$R;That's all you need to do to use them.$R;$PThere are various kinds of$R;the power of thoughts.$R;If you increase cards with similar directions,$R;their powers stack and become stronger.$R;$PThis research and technology is still incomplete,$R;and I can't say it's stable.$R;Still, this technology will surely$R;be a help in your adventures,$R;I think.$R;", GENYA)?;
            ctx.say_t(131, "Well, the explanation ends here for now.$R;About attaching cards to equipment,$R;ask Korchika.$R;As for how to obtain Iris Cards......$R;Bakia seems to often acquire them,$R;so it might be good to ask him.$R;$PI manage the materials needed for$R;processing equipment......so I'll$R;share them with you as needed......$R;", GENYA)?;
            ctx.show_effect_on(GENYA_NPC, 4506)?;
            ctx.say_t(
                131,
                "Ah, um......$R;Sorry the explanation got long......$R;",
                GENYA,
            )?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Iris_1::DoctorStep2, true))
        }
        2 => {
            ctx.say_t(131, "......I'm sorry......$R;Um......when you have time......$R;to listen to my explanation......$R;please......um......$R;......I'm sorry.$R;", GENYA)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Iris_1::DoctorStep2, true))
        }
        _ => Ok(()),
    }
}

fn genya_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "Ah......$R;Are you......an adventurer......?$R;",
        GENYA,
    )?;
    ctx.say_npc_t(0, 0, "Yes, I am......$R;", " ")?;
    ctx.show_effect_on(GENYA_NPC, 4506)?;
    ctx.say_t(131, "Ah, um. I'm sorry.$R;Suddenly being......brought$R;to a place like this......$R;Are......you angry......?$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "No, not really......$R;", " ")?;
    ctx.say_t(131, "I'm sorry......$R;I don't know where to start......$R;$PFirst, this is a research lab$R;researching......Iris Cards.$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "$DHIris Cards$CD?$R;", " ")?;
    ctx.say_t(131, "Yes......it's an unfamiliar term$R;I'm sure......please give me$R;a moment......$R;$PFirst......this research lab is$R;currently being run secretly without$R;being known to organizations related$R;to the state, like the United Knights.$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "Eh, is something wrong?$R;", " ")?;
    ctx.show_effect_on(GENYA_NPC, 4506)?;
    ctx.say_t(
        131,
        "Ah......I'm sorry.$R;Um......because of military use......$R;",
        GENYA,
    )?;
    ctx.show_effect(4506)?;
    ctx.say_npc_t(0, 0, "Military use!?$R;", " ")?;
    ctx.say_npc_t(
        11001974,
        131,
        "......I beg your pardon, but$R;could I explain on her behalf?$R;",
        HALLELUJAH,
    )?;
    ctx.say_npc_t(0, 0, "(Eh, where is that voice coming from?)$R;", " ")?;
    ctx.show_effect_on(GENYA_NPC, 4506)?;
    ctx.say_t(131, "It's the voice of Hallelujah,$R;who is in the corner of the room.$R;Currently, he is helping with$R;my work.$R;$PHe seems to have mysterious powers......$R;but he is a good person......$R;", GENYA)?;
    ctx.say_npc_t(11001974, 131, "I apologize for the sudden interruption.$R;First, this research lab is run with$R;the support of Lulan, the guild master$R;of Guild Motomiya.$R;", HALLELUJAH)?;
    ctx.say_npc_t(0, 0, "From Guild Motomiya?$R;", " ")?;
    ctx.say_npc_t(11001974, 131, "That is correct.$R;Like the underground research lab......$R;the so-called Electelle Laboratory,$R;since the products of this research$R;could potentially be used for military purposes,$R;to prevent monopolization by any specific nation......$R;", HALLELUJAH)?;
    ctx.say_t(131, "From here......I will speak.$R;$PFirst, this is from long ago.$R;At that time, in this world, various nations$R;were at war over limited resources.$R;$PIn Acronia, there was once a country$R;called the Acronia Kingdom, and a country$R;said to have advanced technology.$R;Both have now been entirely lost......$R;", GENYA)?;
    ctx.say_npc_t(
        0,
        0,
        "(This sounds like it'll be a long story......)$R;",
        " ",
    )?;
    ctx.say_t(131, "Ah......I'm sorry.$R;When it comes to research......I don't$R;know where to stop......$R;$PI'll skip a lot of the story, but......$R;the research was to use the power of thoughts$R;as a new energy source,$R;it seems.$R;", GENYA)?;
    ctx.say_t(131, "To light a fireplace,$R;normally you need fire and firewood.$R;You can also use magic to light a fire,$R;but that depletes your magical power.$R;$PWhat caught attention was the$R;inexhaustible energy from the power of thoughts.$R;However, that research was never completed$R;and was suspended.$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "Did the research not go well?$R;", " ")?;
    ctx.say_t(131, "There were various difficulties, but$R;the research was progressing partway.$R;The reason for the suspension was different.$R;$PIn the war, Acropolis City, where the$R;research facility was located, was attacked,$R;and the city was destroyed.$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "......!$R;", " ")?;
    ctx.say_t(131, "The materials excavated at the Electelle Lab$R;are stored as the 'Iris Report,' named after$R;the recorder of the materials,$R;and research was conducted here.$R;As a result, the practical application of$R;the power of thoughts, which was impossible$R;in the past, has partially become possible.$R;$POriginally, I should explain what$R;the power of thoughts is, but$R;first I'll explain what can be done.$R;$PWe can temporarily turn the 'power of thoughts'$R;into matter and imbue it$R;into equipment.$R;", GENYA)?;
    ctx.say_t(131, "For example, if someone strongly holds$R;the thought 'I want to become stronger,'$R;that thought has the direction$R;of 'becoming stronger.'$R;Thoughts like 'I want to protect someone'$R;or 'I don't want to die' are similar.$R;$PEach of these thoughts$R;has its own direction,$R;and contains a mysterious power$R;aligned with that direction.$R;$PBy imbuing that power into$R;weapons, armor, or other equipment,$R;the power of thoughts dwells within the equipment.$R;......Hard to believe, perhaps.$R;", GENYA)?;
    ctx.say_npc_t(0, 0, "I'm getting a little confused......$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Iris_1::MetDoctor, true))
}

// ---- Card Lab: Dreaming Hallelujah (11001974) ----------------------------------------------------------------------

const HALLELUJAH: &str = "Dreaming Hallelujah";
const HALLELUJAH_NPC: u32 = 11001973;
const VERY_WELL: &str = "Very well, then.$R;";
const NO_CARD: &str = "Oh, it seems you don't have$R;that Blank Iris Card.$R;";
const WHICH_HAND: &str = "Then, with my right hand or my left hand,$R;with which shall I imbue the thoughts?$R;Or would it be better$R;to use both hands?$R;";
const EXCHANGE: &str = "Which one will you exchange?";

/// Dreaming Hallelujah (11001974), Card Lab (map 30166000): trades a blank Iris Card for 1, 5 or 10 random Iris
/// Cards.
pub const DREAMING_HALLELUJAH: EventDef = event_def(
    11001974,
    "Script.M30166000.S11001974",
    EventKind::Npc,
    dreaming_hallelujah,
);

fn dreaming_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_npc_t(
            HALLELUJAH_NPC,
            131,
            &format!("Good day,$R;Lady {name}.$R;Is there something you require of me?$R;"),
            HALLELUJAH,
        )?;
        let opts = [
            "Nothing in particular",
            "Exchange cards",
            "Exchange EX cards",
            "Who are you?",
        ];
        match ctx.select("What will you do?", "", &opts).await? {
            1 => ctx.say_npc_t(HALLELUJAH_NPC, 131, VERY_WELL, HALLELUJAH),
            2 => {
                let opts = [
                    "Blank Iris Card",
                    "Blank Iris Card UC",
                    "Blank Iris Card 5",
                    "Blank Iris Card 10",
                    "Cancel",
                ];
                match ctx.select(EXCHANGE, "", &opts).await? {
                    1 => imbue(ctx, 10067300, 1, "Irisx1", true).await,
                    2 => ctx.say_npc_t(HALLELUJAH_NPC, 131, NO_CARD, HALLELUJAH),
                    3 => imbue(ctx, 10067310, 5, "Irisx1", true).await,
                    4 => imbue(ctx, 10067320, 10, "Irisx1", true).await,
                    5 => ctx.say_npc_t(HALLELUJAH_NPC, 131, VERY_WELL, HALLELUJAH),
                    _ => Ok(()),
                }
            }
            3 => match ctx
                .select(
                    EXCHANGE,
                    "",
                    &["EX Blank Iris Card 5", "EX Blank Iris Card 10", "Cancel"],
                )
                .await?
            {
                1 => imbue(ctx, 16003300, 5, "Iris1", false).await,
                2 => imbue(ctx, 16003310, 10, "Iris1", false).await,
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    })
}

/// Trades one `card` for `draws` draws of treasure `group`; `say_missing` tells a PC without the card so.
async fn imbue(
    ctx: &mut ScriptCtx,
    card: u32,
    draws: u32,
    group: &str,
    say_missing: bool,
) -> ScriptResult {
    if ctx.count_item(card)? < 1 {
        if say_missing {
            return ctx.say_npc_t(HALLELUJAH_NPC, 131, NO_CARD, HALLELUJAH);
        }
        return Ok(());
    }
    ctx.say_npc_t(HALLELUJAH_NPC, 131, WHICH_HAND, HALLELUJAH)?;
    let opts = [
        "Right hand",
        "Left hand",
        "Both hands",
        "Never mind, cancel",
    ];
    if ctx
        .select("With which will you imbue the thoughts?", "", &opts)
        .await?
        == 4
    {
        return Ok(());
    }
    // security: the card is taken after the menu and before the draws, so a card dropped while the menu is open
    // ends the script with nothing drawn.
    ctx.take_item(card, 1)?;
    for _ in 0..draws {
        ctx.give_random_treasure(group)?;
    }
    Ok(())
}

// ---- Card Lab: Wrecker Bakia (11001976, 11001978) ------------------------------------------------------------------

const BAKIA: &str = "Wrecker Bakia";
const BAKIA_NPC: u32 = 11001976;
const KORCHIKA: &str = "Ash Korchika";

/// Wrecker Bakia (11001976), Card Lab (map 30166000): shop 269.
pub const WRECKER_BAKIA_SHOP: EventDef = event_def(
    11001976,
    "Script.M30166000.S11001976",
    EventKind::Npc,
    wrecker_bakia_shop,
);

fn wrecker_bakia_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Yo, good work.$R;Right to business... want to make a deal?$R;",
            BAKIA,
        )?;
        match ctx.select("Make a deal?", "", &["Make a deal", "Don't make a deal", "What's on offer?"]).await? {
            1 => ctx.open_shop_buy(269).await,
            2 => ctx.say_t(131, "Hey, when you need that stuff,$R;come back here again.$R;Can't really set this out on the main streets, you know.$R;", BAKIA),
            _ => Ok(()),
        }
    })
}

/// Wrecker Bakia (11001978), Card Lab (map 30166000): welcome talk with Ash Korchika.
pub const WRECKER_BAKIA: EventDef = event_def(
    11001978,
    "Script.M30166000.S11001978",
    EventKind::Npc,
    wrecker_bakia,
);

fn wrecker_bakia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            BAKIA_NPC,
            131,
            "Welcome to our secret hideout!$R;...Or something like that.$R;",
            BAKIA,
        )?;
        ctx.say_t(131, "The girl in the back of the room$R;is the chief researcher here,$R;Dr. Genya.$R;The Marionette over there$R;is Dr. Genya's butler.$R;", KORCHIKA)?;
        ctx.say_npc_t(BAKIA_NPC, 131, "Well, first go say hello$R;to Genya for me.$R;She's shy and slow to warm up to people,$R;but she's also pretty lonely......$R;", BAKIA)?;
        ctx.say_t(131, "Bakia, you don't need$R;to say unnecessary things!$R;$PThat girl is smart, but$R;she's still very young.$R;She has all sorts of difficulties.$R;So please, become her friend too.$R;", KORCHIKA)?;
        ctx.say_npc_t(BAKIA_NPC, 131, "Oh, by the way. You can leave$R;through the entrance, but$R;if you exit through the back of the room$R;it would be a help.$R;", BAKIA)
    })
}

// ---- El Ciel (Upper Level) -----------------------------------------------------------------------------------------

/// Al-Shar Message Board (12001254), El Ciel (Upper Level) (map 11023000): nothing to read.
pub const AL_SHAR_MESSAGE_BOARD_1: EventDef = event_def(
    12001254,
    "Script.M11023000.S12001254",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Message Board (12001255), El Ciel (Upper Level) (map 11023000): nothing to read.
pub const AL_SHAR_MESSAGE_BOARD_2: EventDef = event_def(
    12001255,
    "Script.M11023000.S12001255",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Soldier (11002417), El Ciel (Upper Level) (map 11023000): silent.
pub const AL_SHAR_SOLDIER_1: EventDef = event_def(
    11002417,
    "Script.M11023000.S11002417",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Soldier (11002418), El Ciel (Upper Level) (map 11023000): silent.
pub const AL_SHAR_SOLDIER_2: EventDef = event_def(
    11002418,
    "Script.M11023000.S11002418",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Soldier (11002419), El Ciel (Upper Level) (map 11023000): silent.
pub const AL_SHAR_SOLDIER_3: EventDef = event_def(
    11002419,
    "Script.M11023000.S11002419",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Soldier (11002420), El Ciel (Upper Level) (map 11023000): the Main Story scene, else silent.
pub const AL_SHAR_SOLDIER_4: EventDef = event_def(
    11002420,
    "Script.M11023000.S11002420",
    EventKind::Npc,
    main_story_or_nothing,
);

const MEDAL: u32 = 10083800;
const MICHEL: &str = "Michel";

/// Collector Michel (11002282), El Ciel (Upper Level) (map 11023000): buys a medal for 1500..=974000 gold.
pub const COLLECTOR_MICHEL: EventDef = event_def(
    11002282,
    "Script.M11023000.S11002282",
    EventKind::Npc,
    collector_michel,
);

fn collector_michel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MEDAL)? < 1 {
            return ctx.say_t(111, "Don't bother me on my walk$R;", MICHEL);
        }
        ctx.say_t(131, "Hey, you$R;$R;Yes you, stop looking around$R;", MICHEL)?;
        ctx.say_t(131, "You can't fool me, you have a medal, don't you?$R;It's useless to you anyway$R;I'll trade all the money I have for it, deal?$R;", MICHEL)?;
        match ctx
            .select("Hand over the medal?", "", &["Yes", "No"])
            .await?
        {
            1 => {
                let a = ctx.random(1500, 974000)?;
                ctx.say_t(131, "Ahh! The medal!!$R;", MICHEL)?;
                // security: the medal is taken before the gold, so a medal dropped while the menu is open ends the
                // script with no gold paid.
                ctx.take_item(MEDAL, 1)?;
                ctx.pc_mut(|pc| pc.set_gold(pc.gold() + i64::from(a)))?;
                ctx.say_npc(0, 0, &format!("Received {a} gold"))
            }
            2 => ctx.say_t(
                131,
                "Such a shame$R;Come find me if you change your mind$R;I'll be right here$R;",
                MICHEL,
            ),
            _ => Ok(()),
        }
    })
}

/// Downward-Gazing Man (11002302), El Ciel (Upper Level) (map 11023000): silent.
pub const DOWNWARD_GAZING_MAN: EventDef = event_def(
    11002302,
    "Script.M11023000.S11002302",
    EventKind::Npc,
    nothing,
);

/// Fei (11002423), El Ciel (Upper Level) (map 11023000): silent.
pub const FEI: EventDef = event_def(
    11002423,
    "Script.M11023000.S11002423",
    EventKind::Npc,
    nothing,
);

/// Fran (11002428), El Ciel (Upper Level) (map 11023000): silent.
pub const FRAN: EventDef = event_def(
    11002428,
    "Script.M11023000.S11002428",
    EventKind::Npc,
    nothing,
);

/// Melo (11002422), El Ciel (Upper Level) (map 11023000): silent.
pub const MELO: EventDef = event_def(
    11002422,
    "Script.M11023000.S11002422",
    EventKind::Npc,
    nothing,
);

/// Nair (11002421), El Ciel (Upper Level) (map 11023000): silent.
pub const NAIR: EventDef = event_def(
    11002421,
    "Script.M11023000.S11002421",
    EventKind::Npc,
    nothing,
);

/// Niana (11002424), El Ciel (Upper Level) (map 11023000): the Main Story scene, else silent.
pub const NIANA: EventDef = event_def(
    11002424,
    "Script.M11023000.S11002424",
    EventKind::Npc,
    main_story_or_nothing,
);

/// Old Man (11002387), El Ciel (Upper Level) (map 11023000): the Main Story scene, else silent.
pub const OLD_MAN: EventDef = event_def(
    11002387,
    "Script.M11023000.S11002387",
    EventKind::Npc,
    main_story_or_nothing,
);

pub static EVENTS: &[EventDef] = &[
    DR_GENYA,
    DREAMING_HALLELUJAH,
    WRECKER_BAKIA_SHOP,
    WRECKER_BAKIA,
    AL_SHAR_MESSAGE_BOARD_1,
    AL_SHAR_MESSAGE_BOARD_2,
    AL_SHAR_SOLDIER_1,
    AL_SHAR_SOLDIER_2,
    AL_SHAR_SOLDIER_3,
    AL_SHAR_SOLDIER_4,
    COLLECTOR_MICHEL,
    DOWNWARD_GAZING_MAN,
    FEI,
    FRAN,
    MELO,
    NAIR,
    NIANA,
    OLD_MAN,
];
