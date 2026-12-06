//! Iris card tables. Gacha draws, upgrades and ability totals are computed by the map server.

pub mod ability;
pub mod card;
pub mod draw;
pub mod gacha;

use crate::data::{LoadCx, LoadError, Table};
use crate::partner::run;

pub use ability::{AbilityVector, ReleaseAbility};
pub use card::{IrisCard, Rarity};
pub use draw::IrisDrawRate;
pub use gacha::{GachaKey, IrisExchangeInfo, IrisGacha};

#[derive(Debug, Default)]
pub struct IrisDb {
    pub vectors: Table<u32, AbilityVector>,
    pub cards: Table<u32, IrisCard>,
    /// Blank cards used by the gacha window.
    pub exchange: Table<u32, IrisExchangeInfo>,
    pub gacha: Table<GachaKey, IrisGacha>,
    pub draw_rates: Table<GachaKey, IrisDrawRate>,
}

/// Loads the five iris tables in dependency order.
pub fn load(cx: &mut LoadCx) -> Result<IrisDb, LoadError> {
    let vectors = run(cx, "DB/iris_ability_vector_info.csv", ability::parse_vectors)?;
    let cards = run(cx, "DB/iris_card.csv", |f, t| card::parse_cards(f, t, &vectors))?;
    let exchange = run(cx, "DB/iris_gacha_blank.csv", gacha::parse_blank)?;
    let gacha = run(cx, "DB/iris_gacha_window.csv", |f, t| gacha::parse_window(f, t, &exchange))?;
    // the file on disk is `IrisDrawRate.csv`; the lookup is case-insensitive
    let draw_rates = run(cx, "DB/irisdrawrate.csv", draw::parse_draw_rates)?;
    Ok(IrisDb { vectors, cards, exchange, gacha, draw_rates })
}
