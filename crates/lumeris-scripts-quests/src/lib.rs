//! Event scripts: quest maps: beginner, job, story and seasonal quests.

use lumeris_map_core::script::EventDef;

pub mod beginner_quest_10018001_istoh_cape_1;
pub mod beginner_quest_10018003_istoh_cape_1;
pub mod beginner_quest_10018101_istoh_cape_1;
pub mod beginner_quest_10018102_istoh_cape_1;
pub mod beginner_quest_10018103_istoh_cape_1;
pub mod beginner_quest_10025001_east_acronia_pla_1;
pub mod beginner_quest_10025001_east_acronia_pla_2;
pub mod beginner_quest_10025001_east_acronia_pla_3;
pub mod beginner_quest_30201000_sky_garden_court_1;
pub mod beginner_quest_30203000_in_a_dream_1;
pub mod beginner_quest_50032000_ruins_somewhere_1;
pub mod dual_job_quest_20070050_infinite_corrido_1;
pub mod jj_job_quests_tamer_quest_1;
pub mod job_outfit_quest_lv85_1;
pub mod katy_quest_series_akaneko_1;
pub mod katy_quest_series_akaneko_2;
pub mod katy_quest_series_fresh_green_1;
pub mod katy_quest_series_fresh_green_2;
pub mod katy_quest_series_sumireko_1;
pub mod katy_quest_series_sumireko_2;
pub mod katy_quest_series_sumireko_3;
pub mod main_story_quests_50061000_elevator_room_1;
pub mod seasonal_events_courage_contest_1;
pub mod seasonal_events_courage_contest_2;
pub mod seasonal_events_halloween_1;
pub mod seasonal_events_halloween_2;
pub mod seasonal_events_nanatsumori_academy_1;
pub mod seasonal_events_nanatsumori_academy_2;
pub mod seasonal_events_nanatsumori_academy_3;
pub mod seasonal_events_nanatsumori_academy_4;
pub mod seasonal_events_valentine_1;

/// The event tables of this crate, in load order.
pub static SETS: &[&[EventDef]] = &[
    beginner_quest_10018001_istoh_cape_1::EVENTS,
    beginner_quest_10018003_istoh_cape_1::EVENTS,
    beginner_quest_10018101_istoh_cape_1::EVENTS,
    beginner_quest_10018102_istoh_cape_1::EVENTS,
    beginner_quest_10018103_istoh_cape_1::EVENTS,
    beginner_quest_10025001_east_acronia_pla_1::EVENTS,
    beginner_quest_10025001_east_acronia_pla_2::EVENTS,
    beginner_quest_10025001_east_acronia_pla_3::EVENTS,
    beginner_quest_30201000_sky_garden_court_1::EVENTS,
    beginner_quest_30203000_in_a_dream_1::EVENTS,
    beginner_quest_50032000_ruins_somewhere_1::EVENTS,
    dual_job_quest_20070050_infinite_corrido_1::EVENTS,
    jj_job_quests_tamer_quest_1::EVENTS,
    job_outfit_quest_lv85_1::EVENTS,
    katy_quest_series_akaneko_1::EVENTS,
    katy_quest_series_akaneko_2::EVENTS,
    katy_quest_series_fresh_green_1::EVENTS,
    katy_quest_series_fresh_green_2::EVENTS,
    katy_quest_series_sumireko_1::EVENTS,
    katy_quest_series_sumireko_2::EVENTS,
    katy_quest_series_sumireko_3::EVENTS,
    main_story_quests_50061000_elevator_room_1::EVENTS,
    seasonal_events_courage_contest_1::EVENTS,
    seasonal_events_courage_contest_2::EVENTS,
    seasonal_events_halloween_1::EVENTS,
    seasonal_events_halloween_2::EVENTS,
    seasonal_events_nanatsumori_academy_1::EVENTS,
    seasonal_events_nanatsumori_academy_2::EVENTS,
    seasonal_events_nanatsumori_academy_3::EVENTS,
    seasonal_events_nanatsumori_academy_4::EVENTS,
    seasonal_events_valentine_1::EVENTS,
];
