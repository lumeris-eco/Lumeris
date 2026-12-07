//! Game-data loading: `GameData`, the startup load order, and the shared readers.

pub mod csv;
pub mod num;
pub mod report;
pub mod table;
pub mod text;
pub mod vfs;
pub mod xml;

use std::io;
use std::sync::OnceLock;

use encoding_rs::Encoding;

pub use report::{LoadReport, LoadStat};
pub use table::{Dup, Table};
pub use vfs::DataRoot;

use crate::actor::fictitious::{self, FictitiousActors};
use crate::announce::{self, Announce};
use crate::econ::EconDb;
use crate::event::{self, EnshuDb, OdWarDb};
use crate::exp::{self, ExpTable};
use crate::iris::{self, IrisDb};
use crate::item::{self, DecodeLookups, ItemTables};
use crate::map::{self, MapDb};
use crate::marionette::{self, MarionetteDb};
use crate::mob::{self, AiModeDb, MobDb};
use crate::navi::{self, NaviDb};
use crate::npc::{self, NpcDb};
use crate::partner::{self, PartnerDb};
use crate::quest::{self, QuestDb};
use crate::skill::{self, SkillDb};
use crate::social::{self, RingFameTable};
use crate::theater::{self, TheaterDb};
use crate::title::{self, TitleDb};
use crate::treasure::{self, TreasureDb};

/// Fatal load errors: a missing or unreadable required file or directory, a required file whose content cannot
/// be used at all, plus bad config.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("{file}: {source}")]
    Io { file: String, source: io::Error },
    #[error("{file}: {msg}")]
    Data { file: String, msg: String },
    #[error("unknown encoding {0:?}")]
    Encoding(String),
}

impl LoadError {
    pub fn io(file: &str, source: io::Error) -> Self {
        Self::Io { file: file.to_owned(), source }
    }

    pub fn data(file: &str, msg: impl Into<String>) -> Self {
        Self::Data { file: file.to_owned(), msg: msg.into() }
    }
}

/// Data encodings from the map server config file.
#[derive(Debug, Clone, Copy)]
pub struct DataConfig {
    /// `<dbEncoding>` (default `utf-8`): every CSV.
    pub db_encoding: &'static Encoding,
    /// `<clientEncoding>` (default `Shift_JIS`): `MapInfo.zip` map names.
    pub client_encoding: &'static Encoding,
}

impl DataConfig {
    /// Resolves both encoding labels; an unknown name is a fatal config error.
    pub fn from_labels(db: &str, client: &str) -> Result<Self, LoadError> {
        let enc = |l: &str| Encoding::for_label(l.as_bytes()).ok_or_else(|| LoadError::Encoding(l.to_owned()));
        Ok(Self { db_encoding: enc(db)?, client_encoding: enc(client)? })
    }
}

/// What every loader gets: file access, encodings and the report that collects its [`LoadStat`] rows.
pub struct LoadCx<'r> {
    pub root: &'r DataRoot,
    pub cfg: &'r DataConfig,
    pub report: LoadReport,
}

impl<'r> LoadCx<'r> {
    pub fn new(root: &'r DataRoot, cfg: &'r DataConfig) -> Self {
        Self { root, cfg, report: LoadReport::default() }
    }

    /// A required file, raw bytes; a missing file is fatal.
    pub fn read_bytes(&self, rel: &str) -> Result<Vec<u8>, LoadError> {
        self.root.read(rel).map_err(|e| LoadError::io(rel, e))
    }

    /// A required text file decoded with `db_encoding` (BOM wins, U+FFFD replacement).
    pub fn read_text(&self, rel: &str) -> Result<String, LoadError> {
        self.read_text_with(rel, self.cfg.db_encoding)
    }

    /// A required text file with a hard-coded encoding (`partner_skill_effect.csv` is UTF-8).
    pub fn read_text_with(&self, rel: &str, enc: &'static Encoding) -> Result<String, LoadError> {
        Ok(text::decode_text(&self.read_bytes(rel)?, enc).into_owned())
    }

    /// An optional file: any failure is `warn!` and `None`, the table stays empty.
    pub fn read_bytes_opt(&self, rel: &str) -> Option<Vec<u8>> {
        self.root.read(rel).map_err(|e| tracing::warn!("{rel}: {e}; table left empty")).ok()
    }

    /// Optional text file, see [`Self::read_bytes_opt`].
    pub fn read_text_opt(&self, rel: &str) -> Option<String> {
        self.read_text_opt_with(rel, self.cfg.db_encoding)
    }

    /// Optional text file with a hard-coded encoding (`partner_skill_effect.csv`: UTF-8, missing = skip).
    pub fn read_text_opt_with(&self, rel: &str, enc: &'static Encoding) -> Option<String> {
        self.read_bytes_opt(rel).map(|b| text::decode_text(&b, enc).into_owned())
    }

    /// Lists the files of `dir` matching `pattern` at startup; a missing directory is fatal.
    pub fn search(&self, dir: &str, pattern: &str, recurse: bool) -> Result<Vec<String>, LoadError> {
        self.root.search(dir, pattern, recurse).map_err(|e| LoadError::io(dir, e))
    }
}

/// Every lumeris-db game table, built once by [`GameData::load`] and immutable afterwards.
#[derive(Debug, Default)]
pub struct GameData {
    pub items: ItemTables,
    pub iris: IrisDb,
    pub econ: EconDb,
    pub treasure: TreasureDb,
    pub mobs: MobDb,
    pub partners: PartnerDb,
    pub marionettes: MarionetteDb,
    pub skills: SkillDb,
    pub ring_fame: RingFameTable,
    pub quests: QuestDb,
    pub npcs: NpcDb,
    pub navi: NaviDb,
    pub maps: MapDb,
    pub mob_ai: AiModeDb,
    pub partner_ai: AiModeDb,
    pub fictitious: FictitiousActors,
    pub theater: TheaterDb,
    pub odwar: OdWarDb,
    pub enshu: EnshuDb,
    pub titles: TitleDb,
    pub announce: Vec<Announce>,
    pub exp: ExpTable,
    pub dungeons: crate::map::dungeon::DungeonDb,
}

impl GameData {
    /// Loads every table in dependency order (items before mobs and partners, partner equipment patches applied to
    /// items before skills, and so on). Synchronous; run before any listener starts.
    pub fn load(root: &DataRoot, cfg: &DataConfig) -> Result<(GameData, LoadReport), LoadError> {
        let cx = &mut LoadCx::new(root, cfg);
        let mut econ = EconDb::default();
        let mut items = item::load(cx)?;
        econ.load_enhance(cx)?;
        let iris = iris::load(cx)?;
        econ.load_demic(cx)?;
        econ.load_synthese(cx)?;
        let treasure = treasure::load(cx)?;
        econ.load_fish(cx)?;
        let mobs = mob::load(cx, &items, &treasure)?;
        let (partners, equip_patches) = partner::load(cx, &items)?;
        items.apply_stat_patches(&equip_patches);
        let marionettes = marionette::load(cx)?;
        let skills = skill::load(cx, &partners)?;
        let ring_fame = social::load_ring_fame(cx)?;
        let quests = quest::load(cx)?;
        let npcs = npc::load(cx)?;
        let navi = navi::load(cx)?;
        econ.load_shops(cx, &items)?;
        econ.load_farm(cx)?;
        econ.load_dual_job(cx)?;
        let maps = map::load(cx)?;
        let mob_ai = mob::load_mob_ai(cx)?;
        let partner_ai = load_partner_ai(cx)?;
        let fictitious = fictitious::load(cx)?;
        let theater = theater::load(cx)?;
        let odwar = event::load_odwar(cx)?;
        let enshu = event::load_enshu(cx)?;
        let titles = title::load(cx)?;
        econ.load_tamaire(cx)?;
        let announce = announce::load(cx)?;
        let exp = exp::load(cx)?;
        let dungeons = map::dungeon::load(cx)?;
        let gd = GameData {
            items,
            iris,
            econ,
            treasure,
            mobs,
            partners,
            marionettes,
            skills,
            ring_fame,
            quests,
            npcs,
            navi,
            maps,
            mob_ai,
            partner_ai,
            fictitious,
            theater,
            odwar,
            enshu,
            titles,
            announce,
            exp,
            dungeons,
        };
        Ok((gd, std::mem::take(&mut cx.report)))
    }
}

impl DecodeLookups for GameData {
    fn chip_known(&self, chip_id: i16) -> bool {
        self.econ.chips.by_chip_id(chip_id).is_some()
    }
}

/// `DB/PartnerAI` is missing from the shipped data, so a missing directory is not fatal for it: warn and keep
/// the table empty.
fn load_partner_ai(cx: &mut LoadCx) -> Result<AiModeDb, LoadError> {
    match cx.root.search("DB/PartnerAI", "*.xml", true) {
        Ok(files) => mob::load_ai_files(cx, &files),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            tracing::warn!("DB/PartnerAI missing: PartnerAI table left empty");
            Ok(AiModeDb::default())
        }
        Err(e) => Err(LoadError::io("DB/PartnerAI", e)),
    }
}

static GD: OnceLock<&'static GameData> = OnceLock::new();

/// Leaks `gd` into the process-wide slot (no hot reload, so it is never freed). A second call keeps the first.
pub fn install(gd: GameData) -> &'static GameData {
    GD.get_or_init(|| Box::leak(Box::new(gd)))
}

/// The installed data, for lumeris-map and scripts. Never called inside lumeris-db: loaders receive their inputs as
/// arguments.
pub fn gd() -> &'static GameData {
    GD.get().expect("lumeris_db::data::install was not called at startup")
}
