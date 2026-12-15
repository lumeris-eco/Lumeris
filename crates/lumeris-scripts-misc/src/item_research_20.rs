//! Item events, research group 20: the Repair Kit Box and the Mechanical Heart (Ruby) of the Automata Ruby event.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const REPAIR_KIT_BOX: u32 = 10073900;

/// Repair kit kinds in id order: kit id = 10047800 + 10 * kind + grade (grade 0 Copper, 1 Silver, 2 Gold).
const KIT_KINDS: [&str; 6] = ["Metal", "Accessory", "Garment", "Woodwork", "Leather", "Machinery"];
const KIT_GRADES: [&str; 3] = ["Copper (equip Lv1-29)", "Silver (equip Lv30-59)", "Gold (equip Lv60+)"];

/// Repair Kit Box (90000759), item 10073900: the losing prize of the ECO Town stamp gacha. The published Repair and
/// Stamp pages say it gives one repair kit of any kind the player picks, with durability 1-5. The menu asks the kind,
/// then the grade (18 kits); no source gives the menu wording. The durability is drawn with equal weights over 1-5,
/// since no source gives the distribution.
pub const REPAIR_KIT_BOX_EVENT: EventDef =
    event_def(90000759, "Script.ItemSpecific.S90000759", EventKind::Item, repair_kit_box);

fn repair_kit_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut kinds: Vec<&str> = KIT_KINDS.to_vec();
        kinds.push("Cancel");
        let kind = usize::from(ctx.select("Which repair kit?", "", &kinds).await?);
        if !(1..=KIT_KINDS.len()).contains(&kind) {
            return Ok(());
        }
        let mut grades: Vec<&str> = KIT_GRADES.to_vec();
        grades.push("Cancel");
        let grade = usize::from(ctx.select("Which grade?", "", &grades).await?);
        if !(1..=KIT_GRADES.len()).contains(&grade) {
            return Ok(());
        }
        let kit = 10047800 + 10 * (kind as u32 - 1) + (grade as u32 - 1);
        // security: the box is re-checked after the menus, and the bag room is checked before the box is taken
        if ctx.count_item(REPAIR_KIT_BOX)? == 0 {
            return Ok(());
        }
        if !ctx.check_inventory(kit, 1)? {
            return ctx.say_t(0, "Your inventory is full.", "");
        }
        let dur = ctx.random(1, 5)? as u16;
        // security: the box is taken before the kit is given; take_item fails without taking when it is gone
        ctx.take_item(REPAIR_KIT_BOX, 1)?;
        let mut it = lumeris_db::gd().items.items.new_item(kit, true);
        it.durability = dur;
        it.max_durability = dur;
        ctx.give_item_obj(it)
    })
}

/// Set once the player has heard Red Hand through the Mechanical Heart (Ruby).
const RUBY_HEART_HEARD: &str = "Item_RubyHeart_Heard";
/// West Fort, at the Rashomon Gate side. The log says only "warp to the West Fort entrance"; this cell is our pick.
const WEST_FORT_ENTRANCE: (u32, u8, u8) = (12021000, 9, 127);

/// Mechanical Heart (Ruby) (Event) (90000340), item 10078401: dropped by DEM-Red Hand in the Abandoned Underground
/// Passage 2 of the Automata Ruby event. Dialog, choice, warp and reuse text from the published event log.
/// The first use plays Red Hand's last words and warps to the West Fort entrance; later uses only show a line. The
/// item is kept (Snab needs it next).
pub const RUBY_HEART_EVENT: EventDef =
    event_def(90000340, "Script.ItemSpecific.S90000340", EventKind::Item, ruby_heart);

fn ruby_heart(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_int[RUBY_HEART_HEARD])? != 0 {
            return ctx.say_t(0, "A faint crimson light flickers,$Rbut nothing seems to happen.", "");
        }
        ctx.say_t(0, "A faint crimson light seeps out.$RYou can hear someone's voice...", "")?;
        ctx.say_t(0, "I... lost...?", "Red Hand")?;
        ctx.say_t(0, "...", "")?;
        ctx.say_t(
            0,
            "I see. Yes, that's right.$RJust as that little one said,$Rwe... no, I was afraid.$R$R\
             Thrown away, or forgotten...$RI was too afraid even to find out,$Rand even when we could leave,$R\
             I could not go out on my own.$R$RI knew that taking weapons$Rand growing strong$R\
             would change nothing...$R$RStrange, isn't it...$RBeing afraid. Being angry.$R\
             I always thought a DEM like me$Rhad no such reactions...$Rbut I was wrong.$R$R\
             Hey, tell me...$RWas I weak?$RWas I worthless?",
            "Red Hand",
        )?;
        let pick = ctx
            .select(
                "What will you tell him?",
                "",
                &["Strength is not only one's own", "People can need one another"],
            )
            .await?;
        // the log shows no speaker name in the first branch and "Red Hand" in the second
        let speaker = if pick == 2 {
            ctx.say_t(
                0,
                "You told him, in every word you knew,$Rthat one is not only needed by others:$R\
                 one can make one's own worth,$Rand can freely give worth to others.",
                "",
            )?;
            ctx.say_t(
                0,
                "...I see.$RAh, that's right...$RI was so set on making others accept me$R\
                 that I never even thought$RI could accept others...$R$RThat little one with you...$R\
                 I don't remember it, but long ago,$Rin the 'Body' unit I served with,$R\
                 there was one a bit like it...$R$RIn a battle long ago it went alone$R\
                 on an infiltration mission to the Emil world,$Rand somehow it changed after that...$R\
                 Why do I remember that now?$R$RThe power... to give worth to others.$R\
                 So there was that kind of strength too.$RYou are... strong...",
                "Red Hand",
            )?;
            "Red Hand"
        } else {
            ctx.say_t(
                0,
                "You told him, in every word you knew,$Rthat strength is not only one's own:$R\
                 there is strength found by working with friends,$Rand strength shown outside of battle.",
                "",
            )?;
            ctx.say_t(
                0,
                "...I see.$RAh, that's right...$RSo that was the strength I felt$Rfrom those Dominions$R\
                 when we fought in the underground passage...$R$RIn fighting power alone$R\
                 they should be far too weak$Rto compare with me.$RYet I felt from them$R\
                 a strength I cannot explain.$R$RWhen the passage was buried,$R\
                 had the DEM of the 'Leg' unit been there,$Rit would never have come to this.$R\
                 They were good at building and construction,$Rjust not at fighting,$R\
                 and for that I looked down on them...$R$RTo see it only now...$RYou are... strong...",
                "",
            )?;
            ""
        };
        ctx.say_t(
            0,
            "If I could have been with you,$RI might have learned$Rwhat true strength is.$R$R\
             But it's too late.$RI was defeated.$RThe me talking to you now$Rwill fade away in time.$R$R\
             At the end, I'm glad I could fight$Ra strong one like you.$R$RGrow strong, stronger than now.$R\
             After all, you...$Rdefeated me.$RDon't you lose from here on...",
            speaker,
        )?;
        ctx.say_t(
            0,
            "The light of the Heart Fragment is fading.$RIt seems his existence$Ris slowly vanishing.$R$R\
             If you ask Snab,$Rsomething might still be done.$R$R\
             Monsters will no longer appear$Rin this underground passage.",
            "",
        )?;
        ctx.pc_mut(|pc| pc.c_int[RUBY_HEART_HEARD] = 1)?;
        let (map, x, y) = WEST_FORT_ENTRANCE;
        ctx.warp(map, x, y)
    })
}

pub static EVENTS: &[EventDef] = &[REPAIR_KIT_BOX_EVENT, RUBY_HEART_EVENT];
