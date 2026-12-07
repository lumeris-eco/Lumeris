//! Sky Open Cafe and South Lynn Cape: the Mysterious Maid's hairstyle letters, Quest Reception Ciel, the bulletin
//! board, the cafe helm and the dungeon warp, then the Iron Saus border guards, Blazing Sun, Bradu and the Dark
//! Merchant.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::PcGender;
use lumeris_db::quest::QUEST_STATUS_OPEN;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_map_core::social::find_client;
use lumeris_map_core::timed::NetCafe;
use lumeris_scripts::flags::{HZFlags, Knights};

// ---- Sky Open Cafe: Mysterious Maid (11001020) -------------------------------------------------------------------

const MIDSUMMER_LETTER: u32 = 10020788;
const HIGURASHI_LETTER: u32 = 10020786;
const RENA_LETTER: u32 = 10020791;
const FAIRY_TALE_LETTER: u32 = 10020783;
const MANAGER_LETTER: u32 = 10020785;
const HALLOWEEN_LETTER: u32 = 10020792;
const MODERN_LETTER: u32 = 10020794;
const SONGSTRESS_LETTER: u32 = 10020784;
const MIDWINTER_LETTER: u32 = 10020793;
const VALENTINE_LETTER: u32 = 10020779;
const SWEET_LETTER: u32 = 10020782;
const DEBUT_LETTER: u32 = 10020780;
const PART_TIME_LETTER: u32 = 10020795;
const MILITARY_LETTER: u32 = 10020796;
const LEGENDARY_LETTER: u32 = 10020797;
const TITA_LETTER: u32 = 10020799;
const BELOVED_LETTER: u32 = 10074400;
const BIG_DIPPER_LETTER: u32 = 10074500;
const SUMMER_VACATION_LETTER: u32 = 10074800;
const MIHARU_LETTER: u32 = 10075202;
const ROBIN_LETTER: u32 = 10075201;
const ANGRY_LETTER: u32 = 10075203;
const MARSHA_LETTER: u32 = 10020798;
const WESTERN_ROMANCE_LETTER: u32 = 10075206;
const LIVE_LETTER: u32 = 10075212;
const CLASSIC_LETTER: u32 = 10020770;
const RUTILE_CATALOG: u32 = 10020759;
const PRINCESS_LETTER: u32 = 10020769;
const GEMINI_LETTER: u32 = 10020773;
const SELFISH_LETTER: u32 = 10075211;
const CLASS_PRESIDENT_LETTER: u32 = 10020789;
const NOBLE_LETTER: u32 = 10020790;
const SKY_PIRATE_LETTER: u32 = 10020787;
const SAMURAI_LETTER: u32 = 10020777;
const WILD_LETTER: u32 = 10020776;
const WITCH_LETTER: u32 = 10020775;
const LATIN_LETTER: u32 = 10020774;
const LOVELY_POPULAR_LETTER: u32 = 10020768;

const FEMALE_ONLY: &str = "Female only.$R;";

/// Mysterious Maid (11001020), Sky Open Cafe (map 20081000): trades a hairstyle letter for the hairstyle and wig it
/// names.
pub const MYSTERIOUS_MAID: EventDef =
    event_def(11001020, "Script.M20081000.S11001020", EventKind::Npc, mysterious_maid);

fn mysterious_maid(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let r = ctx
            .select(
                "How can I help you?",
                "",
                &[
                    "New hairstyles",
                    "Midsummer Letter",
                    "Higurashi Letter",
                    "Rena Letter",
                    "Fairy Tale Letter",
                    "Manager Letter",
                    "Halloween Letter",
                    "Modern Letter",
                    "Songstress Letter",
                    "Midwinter Letter",
                    "Valentine Letter",
                    "Sweet Letter",
                    "Debut Letter",
                    "Other",
                    "None",
                ],
            )
            .await?;
        match r {
            1 => new_hairstyles(ctx).await,
            2 => letter_direct(ctx, MIDSUMMER_LETTER, true, 56, 56, "Midsummer Letter required.$R;"),
            3 => {
                letter_menu(
                    ctx,
                    HIGURASHI_LETTER,
                    "Higurashi Letter",
                    &["Rika's Hairstyle", "Satoko's Hairstyle", "Cancel"],
                    &[(53, 255), (52, 255)],
                    "Higurashi Letter required.$R;",
                )
                .await
            }
            4 => {
                if ctx.count_item(RENA_LETTER)? > 0 {
                    if ctx.pc_mut(|pc| pc.gender != PcGender::Male)? {
                        restyle(ctx, 54, 255, RENA_LETTER)?;
                        // security: the look plays a second time, but no second letter is taken
                        look(ctx, 54, 255)?;
                    } else {
                        ctx.say(190, FEMALE_ONLY)?;
                    }
                } else {
                    ctx.say(190, "Rena Letter required.$R;")?;
                }
                Ok(())
            }
            5 => {
                letter_menu(
                    ctx,
                    FAIRY_TALE_LETTER,
                    "Fairy Tale Letter",
                    &["Curly Short", "Loose Braid", "Back"],
                    &[(45, 255), (44, 255)],
                    "Fairy Tale Letter required.$R;",
                )
                .await
            }
            // security: both styles take the Manager Letter that the menu checked
            6 => {
                letter_menu(
                    ctx,
                    MANAGER_LETTER,
                    "Manager Letter",
                    &["Cheeky Ponytail", "Caring Short", "Back"],
                    &[(49, 54), (48, 255)],
                    "Manager Letter required.$R;",
                )
                .await
            }
            7 => {
                if ctx.count_item(HALLOWEEN_LETTER)? > 0 {
                    let r = ctx
                        .select("Halloween Letter", "", &["Twin Tails with Ribbon", "Without Ribbon", "Back"])
                        .await?;
                    match r {
                        1 => {
                            restyle(ctx, 61, 58, HALLOWEEN_LETTER)?;
                            // security: the look plays a second time, but no second letter is taken
                            look(ctx, 61, 58)?;
                        }
                        2 => restyle(ctx, 61, 59, HALLOWEEN_LETTER)?,
                        _ => {}
                    }
                } else {
                    ctx.say(190, "Halloween Letter required.$R;")?;
                }
                Ok(())
            }
            // security: every style takes the Modern Letter that the menu checked
            8 => {
                letter_menu(
                    ctx,
                    MODERN_LETTER,
                    "Modern Letter",
                    &[
                        "Boyish Smooth Short",
                        "Pure Straight Long (with Wig)",
                        "Pure Straight Long (without Wig)",
                        "Back",
                    ],
                    &[(71, 255), (72, 63), (72, 255)],
                    "Modern Letter required.$R;",
                )
                .await
            }
            9 => {
                letter_menu(
                    ctx,
                    SONGSTRESS_LETTER,
                    "Songstress Letter",
                    &["Songstress Fluffy Long Hair", "Back"],
                    &[(47, 255)],
                    "Songstress Letter required.$R;",
                )
                .await
            }
            10 => {
                letter_menu(
                    ctx,
                    MIDWINTER_LETTER,
                    "Midwinter Letter",
                    &["Beloved Straight Long Hair", "Back"],
                    &[(62, 255)],
                    "Midwinter Letter required.$R;",
                )
                .await
            }
            11 => {
                letter_menu(
                    ctx,
                    VALENTINE_LETTER,
                    "Valentine Letter",
                    &["Cute Two Side Up", "Back"],
                    &[(40, 50)],
                    "Valentine Letter required.$R;",
                )
                .await
            }
            12 => {
                letter_menu(
                    ctx,
                    SWEET_LETTER,
                    "Sweet Letter",
                    &["Cream Puff Bob", "Roll Twin Tails", "Back"],
                    &[(42, 255), (43, 51)],
                    "Sweet Letter required.$R;",
                )
                .await
            }
            13 => {
                letter_menu(
                    ctx,
                    DEBUT_LETTER,
                    "Debut Letter",
                    &["Honor Student Long Hair", "Back"],
                    &[(41, 255)],
                    "Debut Letter required.$R;",
                )
                .await
            }
            14 => other_letters(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Sets the hairstyle and wig, then plays the restyle effect and sound.
fn look(ctx: &mut ScriptCtx, hair: u16, wig: u16) -> ScriptResult {
    ctx.set_hair_style(hair)?;
    ctx.set_wig(wig)?;
    ctx.show_effect(4112)?;
    ctx.play_sound(2213, false, 100, 50)
}

/// Restyles the PC for one `letter`.
fn restyle(ctx: &mut ScriptCtx, hair: u16, wig: u16, letter: u32) -> ScriptResult {
    // security: the letter is checked again after the menu wait; without it the look stays unchanged
    if ctx.count_item(letter)? < 1 {
        return Ok(());
    }
    look(ctx, hair, wig)?;
    ctx.take_item(letter, 1)
}

/// A letter with its own style menu: `options` ends with the leave entry, `styles[i]` is (hair, wig) of option
/// `i + 1`. An empty `missing` says nothing without the letter.
async fn letter_menu(
    ctx: &mut ScriptCtx,
    letter: u32,
    title: &str,
    options: &[&str],
    styles: &[(u16, u16)],
    missing: &str,
) -> ScriptResult {
    if ctx.count_item(letter)? > 0 {
        let r = ctx.select(title, "", options).await?;
        if let Some(&(hair, wig)) = usize::from(r).checked_sub(1).and_then(|i| styles.get(i)) {
            restyle(ctx, hair, wig, letter)?;
        }
    } else if !missing.is_empty() {
        ctx.say(190, missing)?;
    }
    Ok(())
}

/// A letter that restyles at once, optionally for female characters only.
fn letter_direct(
    ctx: &mut ScriptCtx,
    letter: u32,
    female_only: bool,
    hair: u16,
    wig: u16,
    missing: &str,
) -> ScriptResult {
    if ctx.count_item(letter)? < 1 {
        return ctx.say(190, missing);
    }
    if female_only && !ctx.pc_mut(|pc| pc.gender != PcGender::Male)? {
        return ctx.say(190, FEMALE_ONLY);
    }
    restyle(ctx, hair, wig, letter)
}

async fn new_hairstyles(ctx: &mut ScriptCtx) -> ScriptResult {
    let r = ctx
        .select(
            "Change to latest hairstyle",
            "",
            &[
                "Part-time Job Letter",
                "Military Letter",
                "Legendary Letter",
                "Tita Letter",
                "Beloved Letter",
                "Big Dipper Letter",
                "Summer Vacation Letter",
                "Itsukushima Miharu Letter",
                "Robin Goodfellow Letter",
                "Angry Letter",
                "Marsha Letter",
                "Western Romance Letter",
                "Classic Letter",
                "Back",
            ],
        )
        .await?;
    match r {
        1 => {
            letter_menu(
                ctx,
                PART_TIME_LETTER,
                "Part-time Job Letter",
                &["Clean Medium", "Clean Short", "Back"],
                &[(73, 255), (74, 255)],
                "Part-time Job Letter required.$R;",
            )
            .await
        }
        2 => {
            letter_menu(
                ctx,
                MILITARY_LETTER,
                "Military Letter",
                &["Rookie Short Pigtails", "Dignified Long Pigtails", "Back"],
                &[(76, 255), (75, 255)],
                "Military Letter required.$R;",
            )
            .await
        }
        3 => {
            letter_menu(
                ctx,
                LEGENDARY_LETTER,
                "Legendary Letter",
                &["Fairy Tale Heroine Long", "Fairy Tale Heroine Short", "Back"],
                &[(78, 255), (77, 255)],
                "",
            )
            .await
        }
        4 => {
            letter_menu(
                ctx,
                TITA_LETTER,
                "Tita Letter",
                &["Tita Letter", "Back"],
                &[(81, 255)],
                "Tita Letter required.$R;",
            )
            .await
        }
        5 => {
            letter_menu(
                ctx,
                BELOVED_LETTER,
                "Beloved Letter",
                &["Beloved Ponytail", "Beloved Ponytail with Ribbon", "Mannish Bob", "Back"],
                &[(82, 64), (82, 66), (79, 255)],
                "Beloved Letter required.$R;",
            )
            .await
        }
        6 => {
            letter_menu(
                ctx,
                BIG_DIPPER_LETTER,
                "Big Dipper Letter",
                &["Yuria's Hairstyle", "Back"],
                &[(83, 255)],
                "Big Dipper Letter required.$R;",
            )
            .await
        }
        7 => {
            letter_menu(
                ctx,
                SUMMER_VACATION_LETTER,
                "Summer Vacation Letter",
                &["Needle Short", "Back"],
                &[(85, 255)],
                "Summer Vacation Letter required.$R;",
            )
            .await
        }
        8 => {
            letter_menu(
                ctx,
                MIHARU_LETTER,
                "Itsukushima Miharu Letter",
                &["Itsukushima Miharu's Hairstyle", "Back"],
                &[(86, 255)],
                "Itsukushima Miharu Letter required.$R;",
            )
            .await
        }
        9 => {
            letter_menu(
                ctx,
                ROBIN_LETTER,
                "Robin Goodfellow Letter",
                &[
                    "Robin Goodfellow's Hairstyle (with Headband)",
                    "Robin Goodfellow's Hairstyle (without Headband)",
                    "Back",
                ],
                &[(87, 69), (88, 69)],
                "Robin Goodfellow Letter required.$R;",
            )
            .await
        }
        10 => {
            letter_menu(
                ctx,
                ANGRY_LETTER,
                "Angry Letter",
                &[
                    "Dolly Curl Hair (with Headset)",
                    "Dolly Curl Hair (without Headset)",
                    "Sweet Dolly Hair",
                    "Back",
                ],
                &[(93, 70), (93, 71), (98, 255)],
                "Angry Letter required.$R;",
            )
            .await
        }
        11 => {
            letter_menu(
                ctx,
                MARSHA_LETTER,
                "Marsha Letter",
                &["Marsha's Hairstyle", "Back"],
                &[(80, 65)],
                "Marsha Letter required.$R;",
            )
            .await
        }
        12 => letter_direct(ctx, WESTERN_ROMANCE_LETTER, true, 100, 255, "Western Romance Letter required.$R;"),
        // security: both styles take the Live Letter that the menu checked
        13 => {
            letter_menu(
                ctx,
                LIVE_LETTER,
                "Live Letter",
                &["Long Braided Pigtails", "Semi-Long Braided Pigtails", "Back"],
                &[(108, 77), (109, 255)],
                "Live Letter required.$R;",
            )
            .await
        }
        // security: the style takes the Classic Letter that the menu checked
        14 => letter_direct(ctx, CLASSIC_LETTER, true, 29, 43, "Classic Letter required.$R;"),
        _ => Ok(()),
    }
}

async fn other_letters(ctx: &mut ScriptCtx) -> ScriptResult {
    let r = ctx
        .select(
            "How can I help you?",
            "",
            &[
                "Rutile Hair Catalog",
                "Princess Letter",
                "Gemini Letter",
                "Selfish Letter",
                "Class President Letter",
                "Noble Letter",
                "Sky Pirate Letter",
                "Samurai Letter",
                "Wild Letter",
                "Witch Letter (Ennui)",
                "Witch Letter (with Hairpin)",
                "Latin Letter",
                "Classic Letter",
                "Lovely Popular Letter",
                "Back",
            ],
        )
        .await?;
    match r {
        1 => {
            letter_menu(
                ctx,
                RUTILE_CATALOG,
                "Rutile Hair Catalog",
                &["Rutile's Hairstyle", "Back"],
                &[(19, 36)],
                "Rutile Hair Catalog required.$R;",
            )
            .await
        }
        2 => {
            letter_menu(
                ctx,
                PRINCESS_LETTER,
                "Princess Letter",
                &["Princess's Hairstyle", "Prince's Hairstyle", "Back"],
                &[(27, 45), (28, 255)],
                "Princess Letter required.$R;",
            )
            .await
        }
        3 => {
            letter_menu(
                ctx,
                GEMINI_LETTER,
                "Gemini Letter",
                &["Long Hair with Tied Section in Back", "Back"],
                &[(31, 44)],
                "Gemini Letter required.$R;",
            )
            .await
        }
        4 => letter_direct(ctx, SELFISH_LETTER, false, 76, 107, "Selfish Letter required.$R;"),
        5 => letter_direct(ctx, CLASS_PRESIDENT_LETTER, false, 57, 255, "Class President Letter required.$R;"),
        6 => letter_direct(ctx, NOBLE_LETTER, false, 60, 57, "Noble Letter required.$R;"),
        7 => letter_direct(ctx, SKY_PIRATE_LETTER, false, 55, 55, "Sky Pirate Letter required.$R;"),
        8 => letter_direct(ctx, SAMURAI_LETTER, false, 39, 49, "Samurai Letter required.$R;"),
        9 => letter_direct(ctx, WILD_LETTER, false, 38, 255, "Wild Letter required.$R;"),
        10 => letter_direct(ctx, WITCH_LETTER, false, 35, 255, "Witch Letter required.$R;"),
        11 => letter_direct(ctx, WITCH_LETTER, false, 36, 255, "Witch Letter required.$R;"),
        12 => letter_direct(ctx, LATIN_LETTER, false, 32, 46, "Latin Letter required.$R;"),
        13 => letter_direct(ctx, CLASSIC_LETTER, false, 29, 45, "Classic Letter required.$R;"),
        14 => letter_direct(ctx, LOVELY_POPULAR_LETTER, false, 26, 255, "Lovely Popular Letter required.$R;"),
        _ => Ok(()),
    }
}

// ---- Sky Open Cafe: Quest Reception Ciel (11001017) --------------------------------------------------------------

const ARMORY_PASS: u32 = 10021000;
const LV90_WEAPON: &str = "LV90_Weapon";

/// Quest Reception Ciel (11001017), Sky Open Cafe (map 20081000): quest counter for the net cafe dungeon (group 41)
/// and, for an Armory Pass, the Lv90 weapon quest (group 72).
pub const QUEST_RECEPTION_CIEL: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh, you have 0 quest points remaining.$R;Come back next time.$R;",
        least_quest_point: 0,
        already_has_quest: "How is your quest going?$RWhat do you need?$R;",
        got_normal_quest: "Alright, I'm counting on you!$R;$RWhen the quest is complete,$R;come back and report to me$R;that you've finished the quest.$R;",
        got_transport_quest: "Yes, the items are too heavy.$R;If you can't bring them all at once,$R;feel free to deliver in batches.$R;",
        quest_completed: "You've worked hard.$R;Quest successfully completed!$R;",
        transport: "Oh... did you bring them all?;",
        quest_canceled: "What a shame......$R;",
        quest_failed: "Did you fail?$R;$R......What a shame.$R;Try harder next time!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11001017, "Script.M20081000.S11001017", EventKind::Npc, quest_reception_ciel)
};

fn quest_reception_ciel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(302, "What kind of quest would you like to take?")?;
        let r = ctx
            .select(
                "What will you do?",
                "",
                &["Labyrinth Crystal Dungeon (Net Cafe)", "Lv90 Weapon Quest!", "Not now!"],
            )
            .await?;
        match r {
            1 => start_cafe_dungeon(ctx).await,
            2 => {
                if ctx.count_item(ARMORY_PASS)? < 1 {
                    return ctx.say(131, "This quest requires an Armory Pass.$R;");
                }
                if ctx.pc_mut(|pc| pc.quest.is_some())? {
                    return ctx.say(131, "You already have a quest.$R;");
                }
                ctx.take_item(ARMORY_PASS, 1)?;
                ctx.pc_mut(|pc| pc.c_int[LV90_WEAPON] = 0)?;
                ctx.handle_quest(72).await
            }
            _ => Ok(()),
        }
    })
}

/// The net cafe dungeon: only the party leader creates the instance, so a member needs a leader with active net
/// cafe benefits and anyone else needs them personally. The tiers are the quests of group 41.
async fn start_cafe_dungeon(ctx: &mut ScriptCtx) -> ScriptResult {
    let now = lumeris_map_core::partner::now();
    // Some(active) for a party member whose leader is someone else; an offline leader counts as not active
    let leader = ctx.with(|w, h| {
        let p = w.pc(h.pc).ok()?;
        let leader = w.social.parties.get(&p.party_id?)?.leader;
        (leader != p.char_id)
            .then(|| find_client(w, leader).and_then(|(_, k)| w.pc(k).ok()).is_some_and(|l| NetCafe::is_active(l, now)))
    })?;
    match leader {
        Some(false) => return ctx.say(131, "Your party leader must be an authorized Net Cafe user.$R;"),
        Some(true) => {}
        None => {
            if !ctx.pc_mut(|pc| NetCafe::is_active(pc, now))? {
                return ctx.say(
                    131,
                    "Only authorized Net Cafe users can take this quest.$R;$RVisit the Sky Open Cafe to activate your Net Cafe benefits.$R;",
                );
            }
        }
    }
    ctx.handle_quest(41).await
}

// ---- Sky Open Cafe: Sky Bulletin Board (12001069) ----------------------------------------------------------------

/// Sky Bulletin Board (12001069), Sky Open Cafe (map 20081000): a short remark.
pub const SKY_BULLETIN_BOARD: EventDef =
    event_def(12001069, "Script.M20081000.S12001069", EventKind::Npc, sky_bulletin_board);

fn sky_bulletin_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Looks like something is written on it?$R;") })
}

// ---- Sky Open Cafe: Sky Cafe Helm (11001018) ---------------------------------------------------------------------

/// Sky Cafe Helm (11001018), Sky Open Cafe (map 20081000): warps back to one of the four Acrolnia plains.
pub const SKY_CAFE_HELM: EventDef = event_def(11001018, "Script.空中之咖啡室輪舵", EventKind::Npc, sky_cafe_helm);

fn sky_cafe_helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let r = ctx
            .select(
                "Going back?",
                "",
                &[
                    "Return to Acrolnia East Plain",
                    "Return to Acrolnia West Plain",
                    "Return to Acrolnia South Plain",
                    "Return to Acrolnia North Plain",
                    "No",
                ],
            )
            .await?;
        match r {
            1 => ctx.warp(10025000, 117, 131),
            2 => ctx.warp(10022000, 143, 122),
            3 => ctx.warp(10031000, 123, 131),
            4 => ctx.warp(10014000, 133, 137),
            _ => Ok(()),
        }
    })
}

// ---- Sky Open Cafe: Warp Event (11001019) ------------------------------------------------------------------------

const WEAPON90_QUEST: u32 = 26500002;

/// Warp Event (11001019), Sky Open Cafe (map 20081000): enters a dungeon of the PC or its party, or creates the
/// dungeon of the Lv90 weapon quest (once per quest) and of quests 10032027..=10032029.
pub const WARP_EVENT: EventDef = event_def(11001019, "Script.M20081000.S11001019", EventKind::Npc, warp_event);

fn warp_event(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.possible_dungeons()?.is_empty() {
            return ctx.warp_to_dungeon().await;
        }
        let Some((id, status)) = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))? else {
            return ctx.say(131, "You haven't taken any quest yet.$R;");
        };
        match id {
            WEAPON90_QUEST => {
                if status != QUEST_STATUS_OPEN {
                    return ctx.say(
                        131,
                        "The quest must be in progress!$R;If failed or completed, take the quest again and come back.$R;",
                    );
                }
                if ctx.pc_mut(|pc| pc.c_int[LV90_WEAPON])? != 0 {
                    return ctx.say(
                        131,
                        "This quest only allows creating the ruins once!$R;You must complete this quest before recreating the ruins!$R;",
                    );
                }
                ctx.pc_mut(|pc| pc.c_int[LV90_WEAPON] = 1)?;
                quest_dungeon(ctx, id).await
            }
            10032027..=10032029 => {
                if status != QUEST_STATUS_OPEN {
                    return ctx.say(
                        131,
                        "The quest must be in progress!$R;If failed or completed, retake the quest and come back.$R;",
                    );
                }
                quest_dungeon(ctx, id).await
            }
            _ => ctx.say(131, "The quest you've taken cannot be entered from here.$R;"),
        }
    })
}

/// Creates the dungeon named by quest `id`, exiting to the cafe, and enters it.
async fn quest_dungeon(ctx: &mut ScriptCtx, id: u32) -> ScriptResult {
    let template = gd().quests.get(id).map_or(0, |q| q.dungeon_id);
    ctx.create_dungeon(template, 20081000, 12, 6)?;
    ctx.warp_to_dungeon().await
}

// ---- South Lynn Cape: Aion Saus Border Guard (11000166) ----------------------------------------------------------

/// Aion Saus Border Guard (11000166), South Lynn Cape (map 10046000): explains how to enter Iron Saus.
pub const BORDER_GUARD_WEST: EventDef =
    event_def(11000166, "Script.M10046000.S11000166", EventKind::Npc, border_guard_west);

fn border_guard_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Welcome to the Iron Saus Federation!$R;$RTo enter the Iron Saus Federation,$R;you must join the 'Southern Army' of$R;the Aclonia Combined Knights,$R;or$R you need$R;the 'Iron Saus Entry Permit'.$R;",
        )
    })
}

/// The greeting for a Southern Army member; no event calls it.
#[allow(dead_code)]
fn border_guard_west_knights(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "Are you part of the Aclonia Combined Knights'$R;'Southern Army'?$R;$RPlease handle entry procedures inside.$R;",
    )
}

/// The story of the monsters on the way to Faist; no event calls it.
#[allow(dead_code)]
fn border_guard_west_tiger_eye(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "Oh my...!$R;Worried about running into$R;'Destruction RX1' or$R;'Crimson Bow' on the way?$R;$POriginally they were small monsters$R;who liked following people and were beloved.$R;$RBut now they've become terrifying creatures$R;that attack people.$R;$PThis change might be heaven's punishment$R;for the people, who knows.$R;$RBut I believe$R;that someday we'll be able to$R;live together again.$R;$PThat's all the story I can tell.$R;",
    )?;
    ctx.say(
        131,
        "Now go take a look toward Faist.$R;The person in front of the bridge near the border$R;will tell you about it.$R;",
    )
}

// ---- South Lynn Cape: Aion Saus Border Guard (11000167) ----------------------------------------------------------

const SILVER_BADGE: u32 = 10009600;
const GOLD_BADGE: u32 = 10009700;
const SILVER_BADGE_TALK: &str = "That's a 'Silver Badge'?$R;$RIn Iron Saus,$R;what's popular is$R;the 'Gold Badge'......$R;$PI have all the items$R;you can exchange a gold badge for.$R;$RIf you have 10 silver badges,$R;I'll trade them for a gold badge!$R;";

/// Aion Saus Border Guard (11000167), South Lynn Cape (map 10046000): trades 10 Silver Badges for a Gold Badge.
pub const BORDER_GUARD_BADGES: EventDef =
    event_def(11000167, "Script.M10046000.S11000167", EventKind::Npc, border_guard_badges);

fn border_guard_badges(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let silver = ctx.count_item(SILVER_BADGE)?;
        if silver < 1 {
            return ctx.say(
                131,
                "Welcome to the Iron Saus Federation!$R;$RThe Iron Saus Federation$R;is under the jurisdiction of the$R;Aclonia Combined Knights' 'Southern Army'.$R;Only those with the 'Iron Saus Entry Permit'$R;may enter.$R;",
            );
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(HZFlags::TalkedToIronSouthBorderGuard))? {
            ctx.say(131, SILVER_BADGE_TALK)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(HZFlags::TalkedToIronSouthBorderGuard, true));
        }
        if silver < 10 {
            return ctx.say(131, SILVER_BADGE_TALK);
        }
        ctx.say(131, "Trade 10 'Silver Badges' for$R;1 'Gold Badge'?$R;")?;
        if ctx.select("Exchange?", "", &["Exchange", "Don't exchange"]).await? != 1 {
            return Ok(());
        }
        // security: the badges are re-checked and traded in one step after the menu
        if !ctx.exchange(&[(SILVER_BADGE, 10)], &[(GOLD_BADGE, 1)])? {
            return ctx.say(131, "Can't give the item!$R;");
        }
        ctx.say(131, "Gave 10 'Silver Badges'$R;and got 1 'Gold Badge'.$R;")?;
        ctx.say(131, "Hope you get something good!$R;")
    })
}

/// The greeting for a Southern Army member; no event calls it.
#[allow(dead_code)]
fn border_guard_badges_knights(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "A member of the Aclonia Combined Knights'$R;'Southern Army'?$R;$RPlease handle entry procedures inside.$R;",
    )
}

// ---- South Lynn Cape: Aion Saus Border Guard (11000379) ----------------------------------------------------------

const KNIGHTS_CERTIFICATE: u32 = 10041500;
const ENTRY_PERMIT: u32 = 10042000;

/// Aion Saus Border Guard (11000379), South Lynn Cape (map 10046000): the border check; a Southern Army knight shows
/// the certificate, anyone else hands in an Iron Saus Entry Permit, and either sets the check as done.
pub const BORDER_GUARD_CHECK: EventDef =
    event_def(11000379, "Script.M10046000.S11000379", EventKind::Npc, border_guard_check);

fn border_guard_check(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (skill, name, done, joined) = ctx.pc_mut(|pc| {
            (
                pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706),
                pc.name.clone(),
                pc.c_mask.test_flag(Knights::SouthBorderCheckDone),
                pc.c_mask.test_flag(Knights::JoinedSouthArmy),
            )
        })?;
        if skill {
            return ctx.say(131, &format!("Oh!$R;Isn't this {name}!$R;$RPlease come in.$R;"));
        }
        if done {
            return ctx.say(131, "Good work!$R;You may pass.$R;");
        }
        if joined {
            ctx.say(
                131,
                "A member of the Aclonia Combined Knights'$R;'Southern Army'?$R;$RPlease show your 'Iron Saus Knights' Certificate'.$R;",
            )?;
            if ctx.select("Show the knights' certificate?", "", &["Show", "Don't show"]).await? == 1 {
                if ctx.count_item(KNIGHTS_CERTIFICATE)? >= 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::SouthBorderCheckDone, true))?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(
                        131,
                        "Alright, no problem.$R;$RFrom now on you can pass through without showing it.$R;",
                    );
                }
                ctx.say(131, "It seems you don't have a knights' certificate.$R;")?;
            }
        }
        if ctx.count_item(ENTRY_PERMIT)? < 1 {
            return ctx.say(
                131,
                "Welcome to the Iron Saus Federation!$R;$RThe Iron Saus Federation is open$R;only to members of the Aclonia Combined Knights' Southern Army$R;or those holding the 'Iron Saus Entry Permit'.$R;$ROnly they may enter.$R;",
            );
        }
        ctx.say(131, "Please show your$R;'Iron Saus Entry Permit'.$R;")?;
        if ctx.select("Show entry permit?", "", &["Show", "Don't show"]).await? == 1 {
            // security: the permit is checked again after the menu, so a dropped permit passes nobody
            if ctx.count_item(ENTRY_PERMIT)? < 1 {
                return Ok(());
            }
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.take_item(ENTRY_PERMIT, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::SouthBorderCheckDone, true))?;
            ctx.say(
                131,
                "Alright, no problem.$R;$RWe'll collect your permit here.$R;$RFrom now on you can pass through without showing it.$R;",
            )
        } else {
            ctx.play_sound(2041, false, 100, 50)?;
            ctx.say(
                131,
                "Without showing the entry permit,$R;you cannot pass through here.$R;$RPlease show the entry permit.$R;",
            )
        }
    })
}

// ---- South Lynn Cape: Blazing Sun (11000429) ---------------------------------------------------------------------

const JERICHO: u32 = 10032800;

/// Blazing Sun (11000429), South Lynn Cape (map 10046000): eats a Jericho if the player gives one.
pub const BLAZING_SUN: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Mooooo~~!!$R;",
        transport: "Moo~moo~!$R;",
        transport_complete_src: "Moo!!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000429, "Script.M10046000.S11000429", EventKind::Npc, blazing_sun)
};

fn blazing_sun(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(JERICHO)? < 1 {
            return ctx.say(111, "......$R;");
        }
        ctx.say(361, "Moo~moo~!$R;")?;
        match ctx.select("Give it to Jericho?", "", &["It's so cute, give it!", "Don't give"]).await? {
            1 => {
                ctx.say(361, "Moo!$R;")?;
                ctx.take_item(JERICHO, 1)?;
                ctx.say(131, "Eating the 'Jericho' so happily!$R;")
            }
            2 => ctx.say(111, "Moo......$R;"),
            _ => Ok(()),
        }
    })
}

// ---- South Lynn Cape: Bradu (11000165) ---------------------------------------------------------------------------

/// Bradu (11000165), South Lynn Cape (map 10046000): talks about Iron Saus Island.
pub const BRADU: EventDef = event_def(11000165, "Script.M10046000.S11000165", EventKind::Npc, bradu);

fn bradu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "This is the southernmost village$R on the Aclonia continent.$R;$RCross the great bridge to the south$R and you'll arrive$R on Iron Saus Island.$R;$PIron Saus Island has an active volcano,$R so it's a very dangerous island.$R;$RIf you want to go, prepare thoroughly$R against the heat and volcanic ash.$R;",
        )
    })
}

// ---- South Lynn Cape: Dark Merchant (11000378) -------------------------------------------------------------------

/// Dark Merchant (11000378), South Lynn Cape (map 10046000): shop 104.
pub const DARK_MERCHANT: EventDef =
    event_def(11000378, "Script.M10046000.S11000378", EventKind::Npc, dark_merchant);

fn dark_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            135,
            "Heh heh heh......$R;$RNot being able to enter the Iron Saus Federation's border$R;is troublesome, isn't it?$R;",
        )?;
        if ctx.select("Want to buy that?", "", &["Buy", "Don't buy"]).await? == 1 {
            ctx.open_shop_buy(104).await?;
            ctx.say(135, "Oh! Thanks!$R;")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    MYSTERIOUS_MAID,
    QUEST_RECEPTION_CIEL,
    SKY_BULLETIN_BOARD,
    SKY_CAFE_HELM,
    WARP_EVENT,
    BORDER_GUARD_WEST,
    BORDER_GUARD_BADGES,
    BORDER_GUARD_CHECK,
    BLAZING_SUN,
    BRADU,
    DARK_MERCHANT,
];
