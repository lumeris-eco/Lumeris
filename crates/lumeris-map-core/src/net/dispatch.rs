//! The opcode table: one row per client packet, 270 rows. Handlers live in the files of the module that owns them.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::server::Server;
use crate::session::Gate;
use crate::world::World;

pub type SyncHandler = fn(&mut World, SessionId, &mut Packet) -> HResult;

/// A handler that reads the DB: an async prelude without the world lock, then a step. The session task awaits it
/// before reading the next packet, so per-client order stays arrival order.
pub type AsyncHandler = for<'a> fn(&'a Arc<Server>, SessionId, Vec<u8>) -> BoxFuture<'a, ()>;

#[derive(Clone, Copy)]
pub enum Route {
    Sync(SyncHandler),
    Async(AsyncHandler),
    /// Opcodes the client sends that need no handling; the packet is accepted and ignored.
    NoOp,
}

/// Looks up the gate and handler of an opcode. `None` = unknown opcode; the caller logs and drops the packet.
pub fn route(op: u16) -> Option<(Gate, Route)> {
    Some(match op {
        0x205B => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_garden_furniture_use)), // c-ff-furniture-use
        0x0690 => (Gate::InWorld, Route::Async(crate::social::chat::on_take_gift)), // c-chat-gift-take
        0x1F76 => (Gate::InWorld, Route::Sync(crate::content::daily_dungeon::on_daily_dungeon_open)), // c-dailydungeon-open
        0x1F78 => (Gate::InWorld, Route::Sync(crate::content::daily_dungeon::on_daily_dungeon_join)), // c-dailydungeon-join
        0x2418 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_set_title)), // c-player-settitle
        0x254C => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_cancel_title_new)), // c-player-title-canclenew
        0x241B => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_title_require)), // c-player-title-require
        0x23AA => (Gate::InWorld, Route::Sync(crate::pc::actor::on_ano_paper_equip)), // c-ano-paper-equip
        0x23AC => (Gate::InWorld, Route::Sync(crate::pc::actor::on_ano_paper_take_off)), // c-ano-paper-takeoff
        0x23A4 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_ano_ui_open)), // c-ano-ui-open
        0x23A6 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_ano_paper_use)), // c-ano-paper-use
        0x23A8 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_ano_paper_compound)), // c-ano-paper-compound
        0x1F59 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_master_enhance_close)), // c-item-masterenhance-close
        0x1F57 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_master_enhance_confirm)), // c-item-masterenhance-confirm
        0x1F55 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_master_enhance_select)), // c-item-masterenhance-select
        0x0697 => (Gate::InWorld, Route::Sync(crate::quest::mob_search::on_monster_search)), // c-monster-search
        0x0699 => (Gate::InWorld, Route::Sync(crate::quest::mob_search::on_boss_search)), // c-boss-search
        0x1CF2 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_face_view)), // c-item-faceview
        0x1CF4 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_face_change)), // c-item-facechange
        0x1CF6 => (Gate::Any, Route::NoOp), // c-item-faceview-close
        0x200D => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_furniture_room_appear)), // c-ff-furniture-room-appear
        0x200E => (Gate::Any, Route::NoOp),
        0x205D => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_furniture_remove)), // c-ff-furniture-remove
        0x2010 => (Gate::InWorld, Route::Async(crate::housing::ff_garden::on_ff_garden_join)), // c-ffgarden-join
        0x2012 => (Gate::InWorld, Route::Async(crate::housing::ff_garden::on_ff_garden_other_join)), // c-ffgarden-join-other
        0x203A => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_f_furniture_castle_setup)), // c-ff-castle-setup
        0x203C => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_furniture_remove_castle)), // c-ff-furniture-remove-castle
        0x2046 => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_furniture_room_enter)), // c-ff-furniture-room-enter
        0x2059 => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_f_furniture_setup)), // c-ff-furniture-setup
        0x20DE => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_f_furniture_unit_setup)), // c-ff-unit-setup
        0x2061 => (Gate::InWorld, Route::Sync(crate::housing::ff_garden::on_ff_furniture_reset)), // c-ff-furniture-reset
        0x216C => (Gate::InWorld, Route::Sync(crate::combat::fishing::on_fish_baits_equip)), // c-ff-fishbait-equip
        0x216E => (Gate::InWorld, Route::Sync(crate::combat::fishing::on_fish_bait_window_close)), // c-ff-fishbait-window-close
        0x2170 => (Gate::InWorld, Route::Sync(crate::combat::fishing::on_fish_book_open)), // c-ff-fishbook-open
        0x2171 => (Gate::InWorld, Route::Sync(crate::combat::fishing::on_fish_book_reward)), // c-ff-fishbook-reward
        0x2172 => (Gate::InWorld, Route::Sync(crate::combat::fishing::on_fish_book_page_request)), // c-ff-fishbook-page-request
        0x22B1 => (Gate::Any, Route::NoOp),
        0x22B2 => (Gate::InWorld, Route::Async(crate::social::tamaire::on_tamaire_rental_request)), // c-tamaire-rental-request
        0x22B4 => (Gate::InWorld, Route::Sync(crate::social::tamaire::on_tamaire_rental_terminate_request)), // c-tamaire-rental-terminate-request
        0x000A => (Gate::Any, Route::Sync(crate::core::login::on_send_version)), // C_SEND_VERSION
        0x0010 => (Gate::Login, Route::Async(crate::core::login::on_login)), // C_LOGIN
        0x001E => (Gate::Any, Route::NoOp),
        0x001F => (Gate::InWorld, Route::Sync(crate::core::login::on_logout)), // c-logout
        0x001C => (Gate::Any, Route::Sync(crate::core::login::on_sso_logout)), // c-sso-logout
        0x0032 => (Gate::Any, Route::Sync(crate::core::login::on_ping)), // C_PING
        0x00B8 => (Gate::Any, Route::NoOp),
        0x01FD => (Gate::Authed, Route::Sync(crate::pc::char_slot::on_char_slot)), // c-char-slot
        0x0208 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_stats_up)), // c-player-stats-up
        0x0222 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_elements)), // c-player-elements
        0x0227 => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_learn)), // c-skill-learn
        0x022B => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_lv_up)), // c-skill-level-up
        0x020C => (Gate::InWorld, Route::Sync(crate::pc::actor::on_request_pc_info)), // c-actor-request-pc-info
        0x0258 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_stats_pre_calc)), // c-player-stats-pre-calc
        0x02B2 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_mirror_open_require)), // c-player-mirror-open
        0x02BE => (Gate::InWorld, Route::Sync(crate::pc::job::on_npc_job_switch)), // c-npc-job-switch
        0x03E8 => (Gate::InWorld, Route::Sync(crate::social::chat::on_chat)), // c-chat-public
        0x0406 => (Gate::InWorld, Route::Sync(crate::social::chat::on_chat_party)), // c-chat-party
        0x0410 => (Gate::InWorld, Route::Sync(crate::social::ring::on_chat_ring)), // c-chat-ring
        0x041A => (Gate::InWorld, Route::Sync(crate::social::chat::on_sign)), // c-chat-sign
        0x05E6 => (Gate::InWorld, Route::Sync(crate::quest::npc::on_npc_event_start)), // c-npc-event-start
        0x05F5 => (Gate::InWorld, Route::Sync(crate::script::reply::on_npc_input_box)), // c-npc-inputbox
        0x05F7 => (Gate::InWorld, Route::Sync(crate::script::reply::on_npc_select)), // c-npc-select
        0x0602 => (Gate::InWorld, Route::Sync(crate::item::window::shop::on_npc_shop_buy)), // c-npc-shop-buy
        0x0604 => (Gate::InWorld, Route::Sync(crate::item::window::shop::on_npc_shop_sell)), // c-npc-shop-sell
        0x0605 => (Gate::InWorld, Route::Sync(crate::item::window::shop::on_npc_shop_close)), // c-npc-shop-close
        0x0611 => (Gate::InWorld, Route::Sync(crate::item::window::exchange::on_item_exchange_window_close)), // c-item-exchange-close
        0x060F => (Gate::InWorld, Route::Sync(crate::item::window::exchange::on_item_exchange_confirm)), // c-item-exchange-confirm
        0x0637 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_chip_close)), // c-dem-chip-close
        0x0638 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_chip_category)), // c-dem-chip-category
        0x063C => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_chip_buy)), // c-dem-chip-buy
        0x062D => (Gate::InWorld, Route::Sync(crate::quest::npc::on_nc_shop_close)), // c-ncshop-close
        0x062E => (Gate::InWorld, Route::Sync(crate::quest::npc::on_nc_shop_category_request)), // c-ncshop-category-request
        0x0632 => (Gate::InWorld, Route::Sync(crate::quest::npc::on_nc_shop_buy)), // c-ncshop-buy
        0x0641 => (Gate::InWorld, Route::Sync(crate::quest::npc::on_v_shop_close)), // c-vshop-close
        0x064A => (Gate::InWorld, Route::Async(crate::quest::npc::on_v_shop_category_request)), // c-vshop-category-request
        0x0654 => (Gate::InWorld, Route::Async(crate::quest::npc::on_v_shop_buy)), // c-vshop-buy
        0x07D0 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_drop)), // c-item-drop
        0x07E4 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_get)), // c-item-get
        0x09C4 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_use)), // c-item-use
        0x09E2 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_move)), // c-item-move
        0x09E7 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_equip)), // c-item-equip
        0x09EA => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_change_slot)), // c-item-change-slot
        0x09F7 => (Gate::InWorld, Route::Sync(crate::item::window::ware::on_item_ware_close)), // c-item-ware-close
        0x09FA => (Gate::InWorld, Route::Sync(crate::item::window::ware::on_item_ware_get)), // c-item-ware-get
        0x09FC => (Gate::InWorld, Route::Sync(crate::item::window::ware::on_item_ware_put)), // c-item-ware-put
        0x09FE => (Gate::InWorld, Route::Sync(crate::item::window::ware::on_item_ware_page)), // c-item-ware-page
        0x0A0A => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_request)), // c-trade-request
        0x0A14 => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_confirm)), // c-trade-confirm
        0x0A15 => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_perform)), // c-trade-perform
        0x0A16 => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_cancel)), // c-trade-cancel
        0x0A1B => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_item)), // c-trade-item
        0x0A0D => (Gate::InWorld, Route::Sync(crate::social::trade::on_trade_request_answer)), // c-trade-request-answer
        0x0FAA => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_range_attack)), // c-skill-range-attack
        0x0F96 => (Gate::Any, Route::NoOp),
        0x0F9F => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_attack)), // c-skill-attack
        0x0FA3 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_return_home)), // c-player-return-home
        0x0FA5 => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_change_battle_status)), // c-skill-change-battle-status
        0x0FD2 => (Gate::Any, Route::NoOp),
        0x11F8 => (Gate::InWorld, Route::Sync(crate::world::movement::on_move)), // c-player-move
        0x11FE => (Gate::InWorld, Route::Sync(crate::pc::map_loaded::on_map_loaded)), // c-player-map-loaded
        0x121D => (Gate::InWorld, Route::Sync(crate::social::chat::on_wait_type)), // c-chat-waittype
        0x1D0B => (Gate::InWorld, Route::Sync(crate::social::chat::on_expression)), // c-chat-expression
        0x1216 => (Gate::InWorld, Route::Sync(crate::social::chat::on_emotion)), // c-chat-emotion
        0x121B => (Gate::InWorld, Route::Sync(crate::social::chat::on_motion)), // c-chat-motion
        0x12CB => (Gate::InWorld, Route::Sync(crate::script::reply::on_npc_pet_select)), // c-npc-pet-select
        0x1387 => (Gate::InWorld, Route::Sync(crate::combat::skill::on_skill_cast)), // c-skill-cast
        0x13B6 => (Gate::InWorld, Route::Sync(crate::item::window::shop::on_npc_synthese)), // c-npc-synthese
        0x13B9 => (Gate::InWorld, Route::Sync(crate::item::window::shop::on_npc_synthese_finish)), // c-npc-synthese-finish
        0x13BA => (Gate::InWorld, Route::Sync(crate::social::chat::on_sit)), // c-chat-sit
        0x13C0 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_equip_repair)), // c-item-equip-repair
        0x13C5 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_enhance_confirm)), // c-item-enhance-confirm
        0x13C7 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_enhance_close)), // c-item-enhance-close
        0x13D9 => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_fusion)), // c-item-fusion
        0x13DD => (Gate::InWorld, Route::Sync(crate::item::window::enhance::on_item_fusion_cancel)), // c-item-fusion-cancel
        0x13E3 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_add_slot_confirm)), // c-iris-add-slot-confirm
        0x13E5 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_add_slot_cancel)), // c-iris-add-slot-cancel
        0x140B => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_assemble)), // c-iris-card-assemble-confirm
        0x140D => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_assemble_cancel)), // c-iris-card-assemble-cancel
        0x177A => (Gate::InWorld, Route::Sync(crate::partner::possession::on_possession_request)), // c-possession-request
        0x177F => (Gate::InWorld, Route::Sync(crate::partner::possession::on_possession_cancel)), // c-possession-cancel
        0x178E => (Gate::InWorld, Route::Sync(crate::partner::possession::on_possession_catalog_request)), // c-possession-catalog-request
        0x1791 => (Gate::InWorld, Route::Sync(crate::partner::possession::on_possession_catalog_item_info_request)), // c-possession-catalog-item-info-request
        0x17A2 => (Gate::InWorld, Route::Sync(crate::partner::possession::on_partner_possession_request)), // c-possession-partner-request
        0x17A4 => (Gate::InWorld, Route::Sync(crate::partner::possession::on_partner_possession_cancel)), // c-possession-partner-cancel
        0x17E8 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_sell)), // c-golem-shop-sell
        0x17EA => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_sell_close)), // c-golem-shop-sell-close
        0x17EB => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_sell_setup)), // c-golem-shop-sell-setup
        0x17F2 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_warehouse)), // c-golem-warehouse
        0x17F4 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_warehouse_set)), // c-golem-warehouse-set
        0x17F8 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_warehouse_get)), // c-golem-warehouse-get
        0x17FC => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_open)), // c-golem-shop-open
        0x17FF => (Gate::Any, Route::NoOp),
        0x1803 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_sell_buy)), // c-golem-shop-sell-buy
        0x181A => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_buy)), // c-golem-shop-buy
        0x181C => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_buy_close)), // c-golem-shop-buy-close
        0x181D => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_buy_setup)), // c-golem-shop-buy-setup
        0x1825 => (Gate::Any, Route::NoOp),
        0x1827 => (Gate::InWorld, Route::Sync(crate::partner::golem::on_golem_shop_buy_sell)), // c-golem-shop-buy-sell
        0x1991 => (Gate::InWorld, Route::Sync(crate::quest::quest::on_quest_detail_request)), // c-quest-detail-request
        0x1965 => (Gate::InWorld, Route::Sync(crate::quest::quest::on_quest_select)), // c-quest-select
        0x191A => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_shop_sell_buy)), // c-player-shop-sell-buy
        0x1915 => (Gate::Any, Route::NoOp),
        0x190A => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_set_shop)), // c-player-setshop-open
        0x190C => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_shop_buy_close)), // c-player-setshop-close
        0x190D => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_set_shop_setup)), // c-player-setshop-setup
        0x1900 => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_shop_open)), // c-player-shop-open
        0x19C9 => (Gate::InWorld, Route::Sync(crate::social::party::on_party_invite)), // c-party-invite
        0x19CB => (Gate::InWorld, Route::Async(crate::social::party::on_party_invite_answer)), // c-party-invite-answer
        0x19CD => (Gate::InWorld, Route::Sync(crate::social::party::on_party_quit)), // c-party-quit
        0x19D2 => (Gate::InWorld, Route::Sync(crate::social::party::on_party_kick)), // c-party-kick
        0x19D7 => (Gate::InWorld, Route::Sync(crate::social::party::on_party_name)), // c-party-name
        0x19FF => (Gate::InWorld, Route::Sync(crate::social::party::on_party_roll)), // c-party-roll
        0x1AAE => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_invite)), // c-ring-invite
        0x1AB7 => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_invite_answer)), // c-ring-invite-answer (decline)
        0x1AB8 => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_invite_answer)), // c-ring-invite-answer (accept)
        0x1ABD => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_quit)), // c-ring-quit
        0x1AC2 => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_kick)), // c-ring-kick
        0x1AD6 => (Gate::InWorld, Route::Sync(crate::social::ring::on_ring_right_set)), // c-ring-right-set
        0x1ADB => (Gate::InWorld, Route::Async(crate::social::ring::on_ring_emblem_upload)), // c-ring-emblem-upload
        0x1AF5 => (Gate::InWorld, Route::Sync(crate::social::community::on_bbs_close)), // c-community-bbs-close
        0x1AFE => (Gate::InWorld, Route::Async(crate::social::community::on_bbs_post)), // c-community-bbs-post
        0x1B08 => (Gate::InWorld, Route::Async(crate::social::community::on_bbs_request_page)), // c-community-bbs-request-page
        // this client sends 0x1B80 only from the World Status > Faction Power menu (the recruit window uses 0x1B8A..)
        0x1B80 => (Gate::InWorld, Route::Sync(crate::content::knight_army::on_faction_power_open)), // c-faction-power
        0x1B8A => (Gate::InWorld, Route::Sync(crate::social::community::on_recruit_create)), // c-community-recruit-create
        0x1B94 => (Gate::InWorld, Route::Sync(crate::social::community::on_recruit_delete)), // c-community-recruit-delete
        0x1B9E => (Gate::InWorld, Route::Sync(crate::social::community::on_recruit)), // c-community-recruit
        0x1BA8 => (Gate::InWorld, Route::Sync(crate::social::community::on_recruit_join)), // c-community-recruit-join
        0x1BAE => (Gate::InWorld, Route::Sync(crate::social::community::on_recruit_request_ans)), // c-community-recruit-request-ans
        0x1BF8 => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_equip)), // c-fgarden-equip
        0x1C02 => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_furniture_setup)), // c-fgarden-furniture-setup
        0x1C07 => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_furniture_use)), // c-fgarden-furniture-use
        0x1C0C => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_furniture_remove)), // c-fgarden-furniture-remove
        0x1C11 => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_furniture_reconfig)), // c-fgarden-furniture-reconfig
        0x1C21 => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_ware_close)), // c-fg-ware-close
        0x1C2A => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_ware_get)), // c-fg-ware-get
        0x1C2F => (Gate::InWorld, Route::Sync(crate::housing::fgarden::on_f_garden_ware_put)), // c-fg-ware-put
        0x1D4C => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_greetings)), // c-player-greetings
        0x1DB0 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_open)), // c-iris-card-open
        0x1DB2 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_close)), // c-iris-card-close
        0x1DB6 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_insert)), // c-iris-card-insert
        0x1DBB => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_remove)), // c-iris-card-remove
        0x1DC9 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_lock)), // c-iris-card-lock
        0x1DCB => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_card_unlock)), // c-iris-card-unlock
        0x1DD9 => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_gacha)), // c-iris-gacha-draw
        0x1DDB => (Gate::InWorld, Route::Sync(crate::content::iris::on_iris_gacha_cancel)), // c-iris-gacha-cancel
        0x1E47 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_demic_close)), // c-dem-demic-close
        0x1E4C => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_demic_initialize)), // c-dem-demic-initialize
        0x1E4E => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_demic_confirm)), // c-dem-demic-confirm
        0x1E50 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_stats_pre_calc)), // c-dem-stats-pre-calc
        0x1E5B => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_cost_limit_close)), // c-dem-cost-limit-close
        0x1E5C => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_cost_limit_buy)), // c-dem-cost-limit-buy
        0x1E7D => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_form_change)), // c-dem-form-change
        0x1E83 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_parts_close)), // c-dem-parts-close
        0x1E87 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_parts_equip)), // c-dem-parts-equip
        0x1E88 => (Gate::InWorld, Route::Sync(crate::content::dem::on_dem_parts_unequip)), // c-dem-parts-unequip
        0x1EAA => (Gate::InWorld, Route::Sync(crate::quest::navi::on_navi_open)), // c-navi-open
        0x1EAB => (Gate::InWorld, Route::Sync(crate::quest::navi::on_navi_list_request)), // c-navi-list-request
        0x1EAC => (Gate::InWorld, Route::Sync(crate::quest::navi::on_navi_category)), // c-navi-category
        0x1EAE => (Gate::InWorld, Route::Sync(crate::quest::navi::on_navi_select)), // c-navi-select
        0x1EB1 => (Gate::Any, Route::NoOp), // c-navi-confirm
        0x1C43 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_select)), // c-mannequin-select
        0x1C45 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_send)), // c-mannequin-send
        0x1C46 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_save)), // c-mannequin-save
        0x1C48 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_setup)), // c-mannequin-setup
        0x1C4A => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_ex_save)), // c-mannequinex-save1
        0x1C4C => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_ex_save)), // c-mannequinex-save2
        0x1C4E => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_ex_save)), // c-mannequinex-save3
        0x1C50 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_ex_save)), // c-mannequinex-save4
        0x1C52 => (Gate::InWorld, Route::Sync(crate::item::window::mannequin::on_mannequin_mng_save)), // c-mannequinmng-save
        0x1EBE => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_change)), // c-item-change
        0x1EC0 => (Gate::InWorld, Route::Sync(crate::item::handlers::on_item_change_cancel)), // c-item-change-cancel
        0x20AE => (Gate::InWorld, Route::Sync(crate::pc::expansion::on_expansion_window_open)), // c-expansion-window-open
        0x20A8 => (Gate::InWorld, Route::Sync(crate::pc::expansion::on_set_expansion)), // c-setexpansion
        0x2141 => (Gate::InWorld, Route::Sync(crate::housing::harvest_box::on_harvest_box)), // c-harvestbox
        0x1EDC => (Gate::InWorld, Route::Sync(crate::pc::actor::on_require_rebirth_reward)), // c-player-require-rebirthreward
        0x1EDE => (Gate::InWorld, Route::Sync(crate::pc::actor::on_char_form_change)), // c-char-form
        0x1EDF => (Gate::Any, Route::NoOp),
        0x0064 => (Gate::Any, Route::NoOp), // c-0064
        0x217C => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_perk_preview)), // c-partner-perk-preview
        0x217E => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_perk_confirm)), // c-partner-perk-confirm
        0x2180 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_ai_mode_selection)), // c-partner-ai-mode-selection
        0x2182 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_ai_open)), // c-partner-ai-detail-open
        0x2184 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_ai_setup)), // c-partner-ai-detail-setup
        0x2186 => (Gate::Any, Route::NoOp), // c-partner-ai-detail-close
        0x218A => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_item_equip)), // c-partner-setequip
        0x2199 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_food_list_set)), // c-partner-setfood
        0x219B => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_auto_feed)), // c-partner-autofeed
        0x219D => (Gate::Any, Route::NoOp), // c-partner-update-request
        0x21A0 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_talk)), // c-partner-talk
        0x21A1 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_motion)), // c-partner-partner-motion
        0x21A2 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_food_cook)), // c-partner-food-cook
        0x2188 => (Gate::InWorld, Route::Sync(crate::partner::partner::on_partner_cube_delete)), // c-partner-cube-delete
        0x0262 => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_equip_open)), // c-player-equip-open
        0x0268 => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_equip_close)), // c-player-equip-close
        0x1C35 => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_furniture_sit)), // c-player-furniture-sit
        0x2064 => (Gate::InWorld, Route::Sync(crate::social::chat::on_player_furniture_sit)), // c-player-furniture-sit
        0x229C => (Gate::Any, Route::NoOp), // c-infinitecorridor-trap
        0x2294 => (Gate::Any, Route::NoOp), // c-infinitecorridor-warp
        0x22E3 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_list_request)), // c-abyssteam-list-request
        0x22E5 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_list_close)), // c-abyssteam-list-close
        0x22E6 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_set_open_request)), // c-abyssteam-set-open-request
        0x22E8 => (Gate::Any, Route::NoOp),
        0x22E9 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_set_create_request)), // c-abyssteam-set-create-request
        0x22EC => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_regist_request)), // c-abyssteam-regist-request
        0x22EF => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_regist_approval)), // c-abyssteam-regist-approval
        0x22F2 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_leave_request)), // c-abyssteam-leave-request
        0x22F4 => (Gate::InWorld, Route::Sync(crate::social::team::on_abyss_team_break_request)), // c-abyssteam-break-request
        0x22F5 => (Gate::InWorld, Route::Sync(crate::content::enshu::on_enshu_join)), // c-enshu-join
        0x235B => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_list_open)), // c-pprotect-list-open
        0x235E => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_created_initi)), // c-pprotect-created-initi
        0x2361 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_created)), // c-pprotect-created-info
        0x2363 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_created_revise)), // c-pprotect-created-revise
        0x2365 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_add1)), // c-pprotect-add-1
        0x2367 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_add)), // c-pprotect-add
        0x2369 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_created_out)), // c-pprotect-created-out
        0x236B => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_created_out)), // c-pprotect-created-out
        0x2374 => (Gate::InWorld, Route::Sync(crate::social::pprotect::on_p_protect_ready)), // c-pprotect-ready
        0x1FE0 => (Gate::InWorld, Route::Sync(crate::social::bond::on_bond_request_from_master)), // c-bond-request-from-master
        0x1FE3 => (Gate::InWorld, Route::Sync(crate::social::bond::on_bond_pupilin_answer)), // c-bond-request-pupilin-answer
        0x1FE4 => (Gate::InWorld, Route::Sync(crate::social::bond::on_bond_request_from_pupilin)), // c-bond-request-from-pupilin
        0x1FE7 => (Gate::InWorld, Route::Sync(crate::social::bond::on_bond_master_answer)), // c-bond-request-master-answer
        0x1FE8 => (Gate::InWorld, Route::Async(crate::social::bond::on_bond_break)), // c-bond-cancel
        0x1A05 => (Gate::InWorld, Route::Sync(crate::quest::mission::on_mission_accept)), // c-mission-accept
        0x1A5E => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_set_option)), // c-player-setoption
        0x22CF => (Gate::InWorld, Route::Sync(crate::content::dual_job::on_dual_job_window_close)), // c-dualjob-change-cancel
        0x22D0 => (Gate::InWorld, Route::Sync(crate::content::dual_job::on_dual_change_request)), // c-dualjob-change-confirm
        0x226A => (Gate::InWorld, Route::Sync(crate::pc::activity::on_activity_recycle_request)), // c-activity-recycle-request
        0x2276 => (Gate::InWorld, Route::Sync(crate::pc::activity::on_activity_recycle_delivery_submit)), // c-activity-recycle-delivery-submit
        0x1F73 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_player_open_daily_stamp)), // c-daily-stamp-open
        0x1F74 => (Gate::InWorld, Route::Sync(crate::pc::actor::on_view_daily_stamp)), // c-daily-stamp-view
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (opcode, is no-op) for every row of the documented command table.
    const ROWS: &[(u16, bool)] = &[
        (0x205B, false), (0x0690, false), (0x1F76, false), (0x1F78, false), (0x2418, false), (0x254C, false),
        (0x241B, false), (0x23AA, false), (0x23AC, false), (0x23A4, false), (0x23A6, false), (0x23A8, false),
        (0x1F59, false), (0x1F57, false), (0x1F55, false), (0x0697, false), (0x0699, false), (0x1CF2, false),
        (0x1CF4, false), (0x1CF6, true), (0x200D, false), (0x200E, true), (0x205D, false), (0x2010, false),
        (0x2012, false), (0x203A, false), (0x203C, false), (0x2046, false), (0x2059, false), (0x20DE, false),
        (0x2061, false), (0x216C, false), (0x216E, false), (0x2170, false), (0x2171, false), (0x2172, false),
        (0x22B1, true), (0x22B2, false), (0x22B4, false), (0x000A, false), (0x0010, false), (0x001E, true),
        (0x001F, false), (0x001C, false), (0x0032, false), (0x00B8, true), (0x01FD, false), (0x0208, false),
        (0x0222, false), (0x0227, false), (0x022B, false), (0x020C, false), (0x0258, false), (0x02B2, false),
        (0x02BE, false), (0x03E8, false), (0x0406, false), (0x0410, false), (0x041A, false), (0x05E6, false),
        (0x05F5, false), (0x05F7, false), (0x0602, false), (0x0604, false), (0x0605, false), (0x0611, false),
        (0x060F, false), (0x0637, false), (0x0638, false), (0x063C, false), (0x062D, false), (0x062E, false),
        (0x0632, false), (0x0641, false), (0x064A, false), (0x0654, false), (0x07D0, false), (0x07E4, false),
        (0x09C4, false), (0x09E2, false), (0x09E7, false), (0x09EA, false), (0x09F7, false), (0x09FA, false),
        (0x09FC, false), (0x09FE, false), (0x0A0A, false), (0x0A14, false), (0x0A15, false), (0x0A16, false),
        (0x0A1B, false), (0x0A0D, false), (0x0FAA, false), (0x0F96, true), (0x0F9F, false), (0x0FA3, false),
        (0x0FA5, false), (0x0FD2, true), (0x11F8, false), (0x11FE, false), (0x121D, false), (0x1D0B, false),
        (0x1216, false), (0x121B, false), (0x12CB, false), (0x1387, false), (0x13B6, false), (0x13B9, false),
        (0x13BA, false), (0x13C0, false), (0x13C5, false), (0x13C7, false), (0x13D9, false), (0x13DD, false),
        (0x13E3, false), (0x13E5, false), (0x140B, false), (0x140D, false), (0x177A, false), (0x177F, false),
        (0x178E, false), (0x1791, false), (0x17A2, false), (0x17A4, false), (0x17E8, false), (0x17EA, false),
        (0x17EB, false), (0x17F2, false), (0x17F4, false), (0x17F8, false), (0x17FC, false), (0x17FF, true),
        (0x1803, false), (0x181A, false), (0x181C, false), (0x181D, false), (0x1825, true), (0x1827, false),
        (0x1991, false), (0x1965, false), (0x191A, false), (0x1915, true), (0x190A, false), (0x190C, false),
        (0x190D, false), (0x1900, false), (0x19C9, false), (0x19CB, false), (0x19CD, false), (0x19D2, false),
        (0x19D7, false), (0x19FF, false), (0x1AAE, false), (0x1AB7, false), (0x1AB8, false), (0x1ABD, false),
        (0x1AC2, false), (0x1AD6, false), (0x1ADB, false), (0x1AF5, false), (0x1AFE, false), (0x1B08, false),
        (0x1B80, false), (0x1B8A, false), (0x1B94, false), (0x1B9E, false), (0x1BA8, false), (0x1BAE, false),
        (0x1BF8, false), (0x1C02, false), (0x1C07, false), (0x1C0C, false), (0x1C11, false), (0x1C21, false),
        (0x1C2A, false), (0x1C2F, false), (0x1D4C, false), (0x1DB0, false), (0x1DB2, false), (0x1DB6, false),
        (0x1DBB, false), (0x1DC9, false), (0x1DCB, false), (0x1DD9, false), (0x1DDB, false), (0x1E47, false),
        (0x1E4C, false), (0x1E4E, false), (0x1E50, false), (0x1E5B, false), (0x1E5C, false), (0x1E7D, false),
        (0x1E83, false), (0x1E87, false), (0x1E88, false), (0x1EAA, false), (0x1EAB, false), (0x1EAC, false),
        (0x1EAE, false), (0x1EB1, true), (0x1C43, false), (0x1C45, false), (0x1C46, false), (0x1C48, false),
        (0x1C4A, false), (0x1C4C, false), (0x1C4E, false), (0x1C50, false), (0x1C52, false), (0x1EBE, false),
        (0x1EC0, false), (0x20AE, false), (0x20A8, false), (0x2141, false), (0x1EDC, false), (0x1EDE, false),
        (0x1EDF, true), (0x0064, true), (0x217C, false), (0x217E, false), (0x2180, false), (0x2182, false),
        (0x2184, false), (0x2186, true), (0x218A, false), (0x2199, false), (0x219B, false), (0x219D, true),
        (0x21A0, false), (0x21A1, false), (0x21A2, false), (0x2188, false), (0x0262, false), (0x0268, false),
        (0x1C35, false), (0x2064, false), (0x229C, true), (0x2294, true), (0x22E3, false), (0x22E5, false),
        (0x22E6, false), (0x22E8, true), (0x22E9, false), (0x22EC, false), (0x22EF, false), (0x22F2, false),
        (0x22F4, false), (0x22F5, false), (0x235B, false), (0x235E, false), (0x2361, false), (0x2363, false),
        (0x2365, false), (0x2367, false), (0x2369, false), (0x236B, false), (0x2374, false), (0x1FE0, false),
        (0x1FE3, false), (0x1FE4, false), (0x1FE7, false), (0x1FE8, false), (0x1A05, false), (0x1A5E, false),
        (0x22CF, false), (0x22D0, false), (0x226A, false), (0x2276, false), (0x1F73, false), (0x1F74, false),
    ];

    #[test]
    fn all_270_rows_present() {
        assert_eq!(ROWS.len(), 270);
        for &(op, noop) in ROWS {
            let (_, r) = route(op).unwrap_or_else(|| panic!("opcode {op:#06X} missing"));
            assert_eq!(matches!(r, Route::NoOp), noop, "opcode {op:#06X}");
        }
        let routed = (0..=u16::MAX).filter(|&op| route(op).is_some()).count();
        assert_eq!(routed, 270);
    }

    #[test]
    fn pre_world_gates() {
        let gate = |op| route(op).map(|(g, _)| g);
        assert_eq!(gate(0x000A), Some(Gate::Any));
        assert_eq!(gate(0x0032), Some(Gate::Any));
        assert_eq!(gate(0x001C), Some(Gate::Any));
        assert_eq!(gate(0x0010), Some(Gate::Login));
        assert_eq!(gate(0x01FD), Some(Gate::Authed));
        assert_eq!(gate(0x001F), Some(Gate::InWorld));
        assert_eq!(gate(0x001E), Some(Gate::Any));
        assert!(route(0x6000).is_none());
    }

    /// Every handler that reads the DB runs as `Route::Async`.
    #[test]
    fn async_routes() {
        let ops: Vec<u16> = (0..=u16::MAX).filter(|&op| matches!(route(op), Some((_, Route::Async(_))))).collect();
        let want = [0x0010, 0x064A, 0x0654, 0x0690, 0x19CB, 0x1ADB, 0x1AFE, 0x1B08, 0x1FE8, 0x2010, 0x2012, 0x22B2];
        assert_eq!(ops, want);
    }
}
