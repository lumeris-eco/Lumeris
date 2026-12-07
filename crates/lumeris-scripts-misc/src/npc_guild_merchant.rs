//! The Guild Merchants of the field maps and the Pastel City Far East shops: shop, bank, a warehouse for a fee and
//! the Token Jewel service. The town Guild Merchants of the Acropolis crate keep their own copy of this menu.

use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;
use lumeris_scripts::bases::token_jewel_service;

const TITLE: &str = "Guild Merchant";

/// The guild merchant menu: buy and sell in `shop`, the bank, the warehouse at `place` for `ware_fee` gold, and the
/// Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, ware_fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee = if ware_fee > 0 { format!("{ware_fee} gold") } else { "free".to_string() };
    let ware = format!("Use warehouse ({fee})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", ware.as_str(), "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            // security: the fee is checked and taken in one step, after the menu reply
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < ware_fee {
                    return false;
                }
                pc.set_gold(pc.gold() - ware_fee);
                true
            })?;
            if paid {
                ctx.open_ware_house(place).await?;
            } else {
                ctx.say_t(131, "Not enough funds!$R;", TITLE)?;
            }
        }
        6 => token_jewel_service(ctx).await?,
        _ => {}
    }
    ctx.say_t(131, "Welcome back next time!$R;", TITLE)
}

/// Guild Merchant (11000048), Gunkan Island (map 10035000): shop 24, bank, Mining Camp warehouse for 100 gold and
/// Token Jewels.
pub const GUNKAN_ISLAND: EventDef = base_event!(
    11000048,
    "Script.M10035000.S11000048",
    Npc,
    guild_merchant(24, 100, WarehousePlace::MiningCamp)
);

/// Guild Merchant (11000050), East Acronia Plains (map 10025000): shop 1, bank, free Acropolis warehouse and Token
/// Jewels.
pub const EAST_ACRONIA_PLAINS: EventDef = base_event!(
    11000050,
    "Script.M10025000.S11000050",
    Npc,
    guild_merchant(1, 0, WarehousePlace::Acropolis)
);

/// Guild Merchant (11000051), West Acronia Plains (map 10022000): shop 1, bank, free Acropolis warehouse and Token
/// Jewels.
pub const WEST_ACRONIA_PLAINS: EventDef = base_event!(
    11000051,
    "Script.M10022000.S11000051",
    Npc,
    guild_merchant(1, 0, WarehousePlace::Acropolis)
);

/// Guild Merchant (11000052), South Acronia Plains (map 10031000): shop 1, bank, free Acropolis warehouse and Token
/// Jewels.
pub const SOUTH_ACRONIA_PLAINS: EventDef = base_event!(
    11000052,
    "Script.M10031000.S11000052",
    Npc,
    guild_merchant(1, 0, WarehousePlace::Acropolis)
);

/// Guild Merchant (11000053), North Acronia Plains (map 10014000): shop 1, bank, free Acropolis warehouse and Token
/// Jewels.
pub const NORTH_ACRONIA_PLAINS: EventDef = base_event!(
    11000053,
    "Script.M10014000.S11000053",
    Npc,
    guild_merchant(1, 0, WarehousePlace::Acropolis)
);

/// Guild Merchant (11000061), South Lynn Cape (map 10046000): shop 26, bank, Iron South warehouse for 100 gold and
/// Token Jewels.
pub const SOUTH_LYNN_CAPE: EventDef = base_event!(
    11000061,
    "Script.M10046000.S11000061",
    Npc,
    guild_merchant(26, 100, WarehousePlace::IronSouth)
);

/// Guild Merchant (11000062), Northalin Cape (map 10001000): shop 28, bank, Northan warehouse for 100 gold and Token
/// Jewels.
pub const NORTHALIN_CAPE: EventDef = base_event!(
    11000062,
    "Script.M10001000.S11000062",
    Npc,
    guild_merchant(28, 100, WarehousePlace::Northan)
);

/// Guild Merchant (11000688), Pastel City Far East Shop (map 30060005): shop 135, bank, Republic of Far East
/// warehouse for 100 gold and Token Jewels.
pub const PASTEL_FAR_EAST_SHOP_1: EventDef = base_event!(
    11000688,
    "Script.M30060005.S11000688",
    Npc,
    guild_merchant(135, 100, WarehousePlace::RepublicOfFarEast)
);

/// Guild Merchant (11000689), Pastel City Far East Shop (map 30060006): shop 139, bank, Republic of Far East
/// warehouse for 100 gold and Token Jewels.
pub const PASTEL_FAR_EAST_SHOP_2: EventDef = base_event!(
    11000689,
    "Script.M30060006.S11000689",
    Npc,
    guild_merchant(139, 100, WarehousePlace::RepublicOfFarEast)
);

pub static EVENTS: &[EventDef] = &[
    GUNKAN_ISLAND,
    EAST_ACRONIA_PLAINS,
    WEST_ACRONIA_PLAINS,
    SOUTH_ACRONIA_PLAINS,
    NORTH_ACRONIA_PLAINS,
    SOUTH_LYNN_CAPE,
    NORTHALIN_CAPE,
    PASTEL_FAR_EAST_SHOP_1,
    PASTEL_FAR_EAST_SHOP_2,
];
