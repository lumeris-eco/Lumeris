//! Actor status buffs: the 12 client-visible flag words of an actor.
//! Never persisted; every login starts all-zero.

use crate::global::Element;

/// The 12 buff flag words. Sent verbatim in 0x157C (all 12 words) and 0x19FA (words 0..10).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BuffSet {
    words: [u32; 12],
}

impl BuffSet {
    /// True when the flag's bit is set in its word.
    pub fn test(&self, f: BuffFlag) -> bool {
        self.words[f.word()] & f.mask() != 0
    }

    /// Sets or clears the flag's bit. Every mask has exactly one bit, so this never touches another flag.
    pub fn set(&mut self, f: BuffFlag, on: bool) {
        if on {
            self.words[f.word()] |= f.mask();
        } else {
            self.words[f.word()] &= !f.mask();
        }
    }

    /// Zeroes all 12 words.
    pub fn clear(&mut self) {
        self.words = [0; 12];
    }

    pub fn words(&self) -> &[u32; 12] {
        &self.words
    }

    /// Raw word write, only for the `!buffscan` GM command, the only path to words 10/11 and bit 31.
    /// An index past 11 is ignored.
    pub fn set_raw_word(&mut self, index: usize, value: u32) {
        if let Some(w) = self.words.get_mut(index) {
            *w = value;
        }
    }

    /// Appends the first `count` words (at most 12), each as a big-endian u32:
    /// 0x157C sends 12 words, 0x19FA sends 10 and then 8 zero bytes.
    pub fn write_be(&self, count: usize, out: &mut Vec<u8>) {
        for w in self.words.iter().take(count) {
            out.extend_from_slice(&w.to_be_bytes());
        }
    }
}

macro_rules! buff_flags {
    ($($(#[$m:meta])* $name:ident = $w:literal : $b:literal,)*) => {
        /// One named buff flag; discriminant = `word * 32 + bit`. The variant names are the names `by_name` accepts.
        /// Words 10/11, bit 31 and a few unused bits (for example word 0 bit 22, word 4 bit 3) have no name.
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum BuffFlag {
            $($(#[$m])* $name = $w * 32 + $b,)*
        }

        impl BuffFlag {
            pub const ALL: &[BuffFlag] = &[$(BuffFlag::$name),*];

            /// Looks a flag up by its name, aliases included.
            pub fn by_name(name: &str) -> Option<BuffFlag> {
                match name {
                    $(stringify!($name) => Some(BuffFlag::$name),)*
                    "Injured" => Some(BuffFlag::INJURED),
                    "BodyWaterElementDown" => Some(BuffFlag::BODY_WATER_ELEMENT_DOWN),
                    _ => None,
                }
            }
        }
    };
}

impl BuffFlag {
    /// Partner "injured" state. intentional: it shares the bit of `StoneResist`, so an injured partner shows the
    /// StoneResist icon on the client and clearing either clears both.
    pub const INJURED: BuffFlag = BuffFlag::StoneResist;
    /// intentional: word 2 bit 20, the bit of `BodyDarkElementUp` (bit 23 looks like the intended one), so the
    /// client shows the dark-element-up icon. No game code sets it; it exists only for name lookup.
    pub const BODY_WATER_ELEMENT_DOWN: BuffFlag = BuffFlag::BodyDarkElementUp;

    pub fn word(self) -> usize {
        self as usize / 32
    }

    pub fn mask(self) -> u32 {
        1 << (self as u16 % 32)
    }
}

/// The `Body<element>ElementUp` flag of an element.
// `Neutral` has no such flag: it is `None` and callers skip it.
pub fn body_element_up(e: Element) -> Option<BuffFlag> {
    use BuffFlag::*;
    match e {
        Element::Neutral => None,
        Element::Fire => Some(BodyFireElementUp),
        Element::Water => Some(BodyWaterElementUp),
        Element::Wind => Some(BodyWindElementUp),
        Element::Earth => Some(BodyEarthElementUp),
        Element::Holy => Some(BodyHolyElementUp),
        Element::Dark => Some(BodyDarkElementUp),
    }
}

/// The `Weapon<element>ElementUp` flag of an element.
// `Neutral` has no such flag, as in `body_element_up`.
pub fn weapon_element_up(e: Element) -> Option<BuffFlag> {
    use BuffFlag::*;
    match e {
        Element::Neutral => None,
        Element::Fire => Some(WeaponFireElementUp),
        Element::Water => Some(WeaponWaterElementUp),
        Element::Wind => Some(WeaponWindElementUp),
        Element::Earth => Some(WeaponEarthElementUp),
        Element::Holy => Some(WeaponHolyElementUp),
        Element::Dark => Some(WeaponDarkElementUp),
    }
}

// One variant per named client bit, in word/bit order. Flags no game code sets are kept: they document which icon
// each client bit shows.
// The label on `Oritorio` (邪恶灵魂, "evil spirit") most likely describes `EvilSpirit`.
buff_flags! {
    Poison = 0:0,
    Stone = 0:1,
    Paralysis = 0:2,
    Sleep = 0:3,
    Silence = 0:4,
    SpeedDown = 0:5,
    Confused = 0:6,
    Frozen = 0:7,
    Stun = 0:8,
    Dead = 0:9,
    CannotMove = 0:10,
    PoisonResist = 0:11,
    StoneResist = 0:12,
    ParalysisResist = 0:13,
    SleepResist = 0:14,
    SilenceResist = 0:15,
    SpeedDownResist = 0:16,
    ConfuseResist = 0:17,
    FrozenResist = 0:18,
    FaintResist = 0:19,
    Sit = 0:20,
    Spirit = 0:21,
    Overweight = 0:23,
    /// 狂战士
    Berserker = 1:0,
    /// 诅咒
    Curse = 1:1,
    /// 透视
    Perspective = 1:2,
    /// 浮游
    Float = 1:3,
    /// 水中呼吸
    BreathingInWater = 1:4,
    /// 透明
    Transparent = 1:5,
    /// 不死
    Undead = 1:6,
    /// 蘑菇
    Mushroom = 1:7,
    Stiff = 1:8,
    /// 咒缚
    TheDamed = 1:9,
    /// 封印
    Sealed = 1:10,
    /// 封魔
    MagicSealed = 1:11,
    /// 准备PY Possession
    GetReadyPossession = 1:12,
    /// 热波防御
    HotGuard = 1:13,
    /// 寒波防御
    ColdGuard = 1:14,
    /// 真空防御
    VacuumGuard = 1:15,
    /// 猛毒
    DeadlyPoison = 1:16,
    /// 神圣羽毛
    HolyFeather = 1:17,
    /// 乌龟架势
    ConstructionOfTheTurtle = 1:18,
    /// 必中阵
    FormationOfDodgeless = 1:19,
    /// 短 剑延迟取消
    ShortSwordDelayCancel = 1:20,
    /// 延迟取消
    DelayCancel = 1:21,
    /// 斧延迟取消
    AxeDelayCancel = 1:22,
    /// 矛延迟取消
    SpearDelayCancel = 1:23,
    /// 弓延迟取消
    BowDelayCancel = 1:24,
    /// 斩击抵抗
    DefenseSlash = 1:25,
    /// 戳刺抵抗
    DefenseStub = 1:26,
    /// 打击抵抗
    DefenseBlow = 1:27,
    /// 再生
    Revive = 1:28,
    /// 这是什么
    PetUp = 1:29,
    /// 点火
    Ignition = 1:30,
    /// 武器の無属性上昇
    WeaponNatureElementUp = 2:0,
    /// 武器の火属性上昇
    WeaponFireElementUp = 2:1,
    /// 武器の水属性上昇
    WeaponWaterElementUp = 2:2,
    /// 武器の水属性上昇
    WeaponWindElementUp = 2:3,
    /// 武器の土属性上昇
    WeaponEarthElementUp = 2:4,
    /// 武器の光属性上昇
    WeaponHolyElementUp = 2:5,
    /// 武器の闇属性上昇
    WeaponDarkElementUp = 2:6,
    /// 武器の無属性減少
    WeaponNatureElementDown = 2:7,
    /// 武器の火属性減少
    WeaponFireElementDown = 2:8,
    /// 武器の水属性減少
    WeaponWaterElementDown = 2:9,
    /// 武器の風属性減少
    WeaponWindElementDown = 2:10,
    /// 武器の土属性減少
    WeaponEarthElementDown = 2:11,
    /// 武器の光属性減少
    WeaponLightElementDown = 2:12,
    /// 武器の闇属性減少
    WeaponDarkElementDown = 2:13,
    /// 体の無属性上昇
    BodyNatureElementUp = 2:14,
    /// 体の火属性上昇
    BodyFireElementUp = 2:15,
    /// 体の水属性上昇
    BodyWaterElementUp = 2:16,
    /// 体の風属性上昇
    BodyWindElementUp = 2:17,
    /// 体の土属性上昇
    BodyEarthElementUp = 2:18,
    /// 体の光属性上昇
    BodyHolyElementUp = 2:19,
    /// 体の闇属性上昇
    BodyDarkElementUp = 2:20,
    /// 体の無属性減少
    BodyNatureElementDown = 2:21,
    /// 体の火属性減少
    BodyFireElementDown = 2:22,
    /// 体の風属性減少
    BodyWindElementDown = 2:24,
    /// 体の土属性減少
    BodyEarthElementDown = 2:25,
    /// 体の光属性減少
    BodyLightElementDown = 2:26,
    /// 体の闇属性減少
    BodyDarkElementDown = 2:27,
    /// 最大HP上昇
    MaxHPUp = 3:0,
    /// 最大MP上昇
    MaxMPUp = 3:1,
    /// 最大SP上昇
    MaxSPUp = 3:2,
    /// 移動力上昇
    MoveSpeedUp = 3:3,
    /// 最小攻撃力上昇
    MinAtkUp = 3:4,
    /// 最大攻撃力上昇
    MaxAtkUp = 3:5,
    /// 最小魔法攻撃力上昇
    MinMagicAtkUp = 3:6,
    /// 最大魔法攻撃力上昇
    MaxMagicAtkUp = 3:7,
    /// 防御率上昇
    DefRateUp = 3:8,
    /// 防御力上昇
    DefUp = 3:9,
    /// 魔法防御率上昇
    MagicDefRateUp = 3:10,
    /// 魔法防御力上昇
    MagicDefUp = 3:11,
    /// 近距離命中率上昇
    ShortHitUp = 3:12,
    /// 遠距離命中率上昇
    LongHitUp = 3:13,
    /// 魔法命中率上昇
    MagicHitUp = 3:14,
    /// 近距離回避率上昇
    ShortDodgeUp = 3:15,
    /// 遠距離回避上昇
    LongDodgeUp = 3:16,
    /// 魔法抵抗上昇
    MagicAvoidUp = 3:17,
    /// クリティカル率上昇
    CriticalRateUp = 3:18,
    /// クリティカル回避率上昇
    CriticalDodgeUp = 3:19,
    /// HP回復率上昇
    HPRegenUp = 3:20,
    /// MP回復率上昇
    MPRegenUp = 3:21,
    /// SP回復率上昇
    SPRegenUp = 3:22,
    /// 攻撃スピード上昇
    AttackSpeedUp = 3:23,
    /// 詠唱スピード上昇
    CastSpeedUp = 3:24,
    /// STR上昇
    STRUp = 3:25,
    /// DEX上昇
    DEXUp = 3:26,
    /// INT上昇
    INTUp = 3:27,
    /// VIT上昇
    VITUp = 3:28,
    /// AGI上昇
    AGIUp = 3:29,
    /// MAG上昇
    MagUp = 3:30,
    /// 最大HP減少
    MaxHPDown = 4:0,
    /// 最大MP減少
    MaxMPDown = 4:1,
    /// 最大SP減少
    MaxSPDown = 4:2,
    /// 最小攻撃力減少
    MinAtkDown = 4:4,
    /// 最大攻撃力減少
    MaxAtkDown = 4:5,
    /// 最小魔法攻撃力減少
    MinMagicAtkDown = 4:6,
    /// 最大魔法攻撃力減少
    MaxMagicAtkDown = 4:7,
    /// 防御率減少
    DefRateDown = 4:8,
    /// 防御力減少
    DefDown = 4:9,
    /// 魔法防御率減少
    MagicDefRateDown = 4:10,
    /// 魔法防御力減少
    MagicDefDown = 4:11,
    /// 近距離命中率減少
    ShortHitDown = 4:12,
    /// 遠距離命中率減少
    LongHitDown = 4:13,
    /// 魔法命中率減少
    MagicHitDown = 4:14,
    /// 近距離回避率減少
    ShortDodgeDown = 4:15,
    /// 遠距離回避率減少
    LongDodgeDown = 4:16,
    /// 魔法抵抗率減少
    MagicAvoidDown = 4:17,
    /// クリティカル率減少
    CriticalRateDown = 4:18,
    /// クリティカル回避率減少
    CriticalDodgeDown = 4:19,
    /// HP回復率減少
    HPRegenDown = 4:20,
    /// MP回復率減少
    MPRegenDown = 4:21,
    /// SP回復率減少
    SPRegenDown = 4:22,
    /// 攻撃スピード減少
    AttackSpeedDown = 4:23,
    /// 詠唱スピード減少
    CastSpeedDown = 4:24,
    /// STR減少
    STRDown = 4:25,
    /// DEX減少
    DEXDown = 4:26,
    /// INT減少
    INTDown = 4:27,
    /// VIT減少
    VITDown = 4:28,
    /// AGI減少
    AGIDown = 4:29,
    /// MAG減少
    MAGDown = 4:30,
    Zombie = 5:0,
    /// リボーン
    Reborn = 5:1,
    /// 演奏中
    Playing = 5:2,
    PinionLock = 5:3,
    /// 光魔法封印
    LightMagicSealed = 5:4,
    /// オーバーレンジ
    OverRange = 5:5,
    /// 2转吸血
    LifeTake = 5:6,
    /// 恐怖
    Horrible = 5:7,
    /// 経験値上昇
    EXPUp = 5:8,
    /// パッシング
    Passing = 5:9,
    /// 回復不可能
    NoRegen = 5:10,
    /// エンチャントブロック
    EnchantmentBlock = 5:11,
    /// ソリッドボディ
    SolidBody = 5:12,
    /// ブラッディウエポン
    BloodyWeapon = 5:13,
    /// フレア
    Flare = 5:14,
    /// ガンディレイキャンセル
    GunDelayCancel = 5:15,
    /// ダブルアップ
    DoubleUp = 5:16,
    /// ATフィールド
    ATField = 5:17,
    /// 根性
    Spirit3RD = 5:18,
    /// 物理攻撃付加
    PhysicAtkAddition = 5:19,
    /// 死んだふり
    PlayingDead = 5:20,
    /// パパ点火
    PapaIgintion = 5:21,
    TurningPurple = 5:22,
    /// 精密射撃
    PrecisionFire = 5:23,
    /// オーバーチューン
    OverTune = 5:24,
    /// 警戒
    Warning = 5:25,
    /// リフレクション
    Reflection = 5:26,
    /// エンチャントウエポン
    EnchantWeapon = 5:27,
    /// 邪恶灵魂
    Oritorio = 5:28,
    EvilSpirit = 5:29,
    /// フレイムハート
    FlameHart = 5:30,
    state190 = 6:0,
    /// オーバーワーク
    OverWork = 6:1,
    /// ディレイキャンセル
    DelayCancel3RD = 6:2,
    /// 赤くなる
    TurningRed = 6:3,
    /// フェニックス
    Phoenix = 6:4,
    /// スタミナテイク
    StaminaTake = 6:5,
    /// マナの守護
    ManaGuard = 6:7,
    /// チャンプモンスターキラー状態
    StateOfMonsterKillerChamp = 6:8,
    /// 竜眼開放
    OpenDragonEye = 6:9,
    /// 温泉効果
    EffectOfHotSpring = 6:10,
    /// 武器属性無効化
    WeaponElementInvalid = 6:11,
    /// 防御属性無効化
    GuardElementInvalid = 6:12,
    /// ロケットブースター点火
    RocketBoosterIgintion = 6:13,
    /// 斧头达人
    MasterOfAxe = 6:14,
    /// 剑达人
    MasterOfSword = 6:15,
    /// 矛达人
    MasterOfSpear = 6:16,
    /// 枪达人
    MasterOfGun = 6:17,
    /// 三转主要技能效果强力增强
    MainSkillPowerUp3RD = 6:18,
    /// 三转HP增强
    MaxHPUp3RD = 6:19,
    /// 三转MP增强
    MaxMPUp3RD = 6:20,
    /// 三转SP增强
    MaxSPUp3RD = 6:21,
    /// 三转ATK增强
    AtkUp3RD = 6:22,
    /// 三转MATK增强
    MagicAtkUp3RD = 6:23,
    /// 三转DEF增强
    DefUp3RD = 6:24,
    /// 三转MDEF增强
    MagicDefUp3RD = 6:25,
    /// 三转Hit增强
    HitUp3RD = 6:26,
    /// 三转AVOID增强
    AvoidUp3RD = 6:27,
    /// 三转cspd增强
    CastSpeedUp3RD = 6:28,
    /// 三转PAYL增强
    PaylUp3RD = 6:29,
    /// 三转CAPA增强
    CAPAUp3RD = 6:30,
    /// 三转HP吸收
    HPDrain3RD = 7:0,
    /// 三转MP吸收
    MPDrain3RD = 7:1,
    /// 三转SP吸收
    SPDrain3RD = 7:2,
    Unknow1 = 7:3,
    Unknow2 = 7:4,
    Unknow3 = 7:5,
    WaveDamageFixed3RD = 7:6,
    GunMultiShot3RD = 7:7,
    KillingMark = 7:8,
    AtkMatkSwap3RD = 7:9,
    ElementBodyImbue3RD = 7:10,
    ElementWeaponImbue3RD = 7:11,
    Robot2FootAtkUp3RD = 7:12,
    RobotUnknowStateDown3RD = 7:13,
    /// FO物质拘束
    WeaponFobbiden3RD = 7:14,
    /// 三转受伤害提升伤害标记
    GetDamageUpDamageMark3RD = 7:15,
    /// 三转伤害降低精神标记
    DamageReduceSpriteMark3RD = 7:16,
    /// 三转J速
    JSpeed3RD = 7:17,
    HumanBloodVessel3RD = 7:18,
    ThornSpike3RD = 7:19,
    /// 三转鬼人斩
    DevilStance = 7:20,
    /// 三转宙斯盾イージス
    Aegis3RD = 7:21,
    PossessorSeal3RD = 7:22,
    FourElementImbue3RD = 7:23,
    Robot2FootDefUp3RD = 7:24,
    RobotUnknown3RD = 7:25,
    SkillSilence3RD = 7:26,
    TargetCritRateUp3RD = 7:27,
    PossessionProtect3RD = 7:28,
    Insight3RD = 7:29,
    MagicResist3RD = 7:30,
    RobotAtkSpeedUp3RD = 8:0,
    RobotAtkSpeedDown3RD = 8:1,
    WeaknessShot3RD = 8:2,
    IgnitionViolet = 8:3,
    Unknow27 = 8:4,
    WeaponEnhance3RD = 8:5,
    Rhetoric3RD = 8:6,
    MasterProtection = 8:7,
    MonsterChange3RD = 8:8,
    BookOfKnowledge3RD = 8:9,
    PlantParasite3RD = 8:10,
    Pactio3RD = 8:11,
    AdvanceAbility3RD = 8:12,
    Fenrir3RD = 8:13,
    Blocking = 8:14,
    FishingState = 8:15,
    SearchWeakPoint3RD = 8:16,
    Unknow4 = 8:17,
    /// 冒险3转JOB50技能BUFF
    ArtfulTrap = 8:18,
    Unknow6 = 8:19,
    Unknow7 = 8:20,
    Unknow8 = 8:21,
    Unknow9 = 8:22,
    /// 流水攻势
    SwordEaseSp = 8:23,
    Unknow11 = 8:24,
    Unknow12 = 8:25,
    Unknow13 = 8:26,
    Unknow14 = 8:27,
    Unknow15 = 8:28,
    /// 2转MP吸收
    Unknow16 = 8:29,
    Unknow17 = 8:30,
    SoulHand = 9:0,
    PrecisionStrike = 9:1,
    EvilFlame = 9:2,
    NineTailFoxCharm = 9:3,
    Armament = 9:4,
    ArmamentSideEffect = 9:5,
    EvilSoul = 9:6,
}

#[cfg(test)]
mod tests {
    use super::BuffFlag::*;
    use super::*;

    fn with(flags: &[BuffFlag]) -> BuffSet {
        let mut b = BuffSet::default();
        for &f in flags {
            b.set(f, true);
        }
        b
    }

    fn hex_of(spaced: &str) -> String {
        spaced.split_whitespace().collect()
    }

    #[test]
    fn default_zero() {
        assert_eq!(BuffSet::default().words(), &[0; 12]);
    }

    #[test]
    fn set_two() {
        assert_eq!(with(&[Poison, Sit]).words()[0], 0x0010_0001);
    }

    #[test]
    fn clear_one() {
        let mut b = with(&[Poison, Sit]);
        b.set(Poison, false);
        assert_eq!(b.words()[0], 0x0010_0000);
        assert!(b.test(Sit));
    }

    #[test]
    fn clear_unset_is_noop() {
        let mut b = BuffSet::default();
        b.set(Poison, false);
        assert_eq!(b.words()[0], 0);
    }

    #[test]
    fn injured_is_stone_resist() {
        let mut b = with(&[StoneResist]);
        b.set(BuffFlag::INJURED, false);
        assert_eq!(b.words()[0], 0);
        assert!(!b.test(StoneResist));
    }

    #[test]
    fn body_water_element_down_bit20() {
        let b = with(&[BuffFlag::BODY_WATER_ELEMENT_DOWN]);
        assert_eq!(b.words()[2], 0x0010_0000);
        assert!(b.test(BodyDarkElementUp));
    }

    #[test]
    fn word5() {
        assert_eq!(with(&[FlameHart, EvilSpirit]).words()[5], 0x6000_0000);
    }

    #[test]
    fn mag_up_down() {
        let b = with(&[MagUp, MAGDown]);
        assert_eq!((b.words()[3], b.words()[4]), (0x4000_0000, 0x4000_0000));
    }

    #[test]
    fn word9() {
        assert_eq!(with(&[SoulHand, EvilSoul]).words()[9], 0x41);
    }

    #[test]
    fn t10_clear() {
        let mut b = with(BuffFlag::ALL);
        b.set_raw_word(11, 7);
        b.clear();
        assert_eq!(b.words(), &[0; 12]);
    }

    #[test]
    fn t11_body_element_up() {
        let wm = |f: Option<BuffFlag>| f.map(|f| (f.word(), f.mask()));
        assert_eq!(wm(body_element_up(Element::Fire)), Some((2, 1 << 15)));
        assert_eq!(wm(body_element_up(Element::Holy)), Some((2, 1 << 19)));
        assert_eq!(wm(body_element_up(Element::Dark)), Some((2, 1 << 20)));
        assert_eq!(body_element_up(Element::Neutral), None);
        for &e in Element::ALL {
            assert_eq!(
                BuffFlag::by_name(&format!("Body{e:?}ElementUp")),
                body_element_up(e)
            );
        }
    }

    #[test]
    fn t11b_weapon_element_up() {
        let wm = |f: Option<BuffFlag>| f.map(|f| (f.word(), f.mask()));
        assert_eq!(wm(weapon_element_up(Element::Fire)), Some((2, 1 << 1)));
        assert_eq!(wm(weapon_element_up(Element::Holy)), Some((2, 1 << 5)));
        assert_eq!(wm(weapon_element_up(Element::Dark)), Some((2, 1 << 6)));
        assert_eq!(weapon_element_up(Element::Neutral), None);
        for &e in Element::ALL {
            assert_eq!(
                BuffFlag::by_name(&format!("Weapon{e:?}ElementUp")),
                weapon_element_up(e)
            );
        }
    }

    #[test]
    fn flag_table_sanity() {
        // 274 names = 272 variants + 2 aliases
        assert_eq!(BuffFlag::ALL.len(), 272);
        let mut seen = std::collections::HashSet::new();
        for &f in BuffFlag::ALL {
            assert!(f.word() < 10, "{f:?}");
            assert_eq!(f.mask().count_ones(), 1);
            assert!(seen.insert(f as u16), "{f:?}");
            assert_eq!(BuffFlag::by_name(&format!("{f:?}")), Some(f));
        }
        assert_eq!(
            (BuffFlag::INJURED.word(), BuffFlag::INJURED.mask()),
            (0, 0x1000)
        );
        assert_eq!(BuffFlag::by_name("Injured"), Some(StoneResist));
        assert_eq!(
            BuffFlag::by_name("BodyWaterElementDown"),
            Some(BodyDarkElementUp)
        );
        assert_eq!(BuffFlag::by_name("AttractMarch"), None);
        assert_eq!((Overweight.word(), Overweight.mask()), (0, 0x0080_0000));
        assert_eq!((Ignition.word(), Ignition.mask()), (1, 0x4000_0000));
        assert_eq!((MaxSPUp3RD.word(), MaxSPUp3RD.mask()), (6, 0x0020_0000));
        assert_eq!((Unknow17.word(), Unknow17.mask()), (8, 0x4000_0000));
    }

    /// The actor buff packet 0x157C, 54 bytes.
    fn actor_buff(actor_id: u32, b: &BuffSet) -> Vec<u8> {
        let mut p = vec![0x15, 0x7c];
        p.extend_from_slice(&actor_id.to_be_bytes());
        b.write_be(12, &mut p);
        p
    }

    #[test]
    fn actor_buff_bytes() {
        let b = with(&[Poison, Sit, Berserker, MaxHPUp, FlameHart, SoulHand]);
        let p = actor_buff(0x1234, &b);
        assert_eq!(p.len(), 54);
        assert_eq!(
            hex::encode(&p),
            hex_of(
                "15 7c 00 00 12 34 00 10 00 01 00 00 00 01 00 00 00 00 00 00 00 01 00 00 00 00 40 00 00 00
                 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00 00"
            )
        );
    }

    #[test]
    fn party_member_buff_bytes() {
        let b = with(&[Poison, Dead]);
        let mut p = vec![0x19, 0xfa];
        p.extend_from_slice(&2u32.to_be_bytes());
        p.extend_from_slice(&0xABCDu32.to_be_bytes());
        b.write_be(10, &mut p);
        p.extend_from_slice(&[0; 8]);
        assert_eq!(p.len(), 58);
        assert_eq!(
            hex::encode(&p),
            hex_of(
                "19 fa 00 00 00 02 00 00 ab cd 00 00 02 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
                 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00"
            )
        );
    }

    #[test]
    fn bit31_raw_word() {
        let mut b = BuffSet::default();
        b.set_raw_word(5, 0x8000_0000);
        b.set_raw_word(12, 1); // out of range: ignored
        assert_eq!(&actor_buff(0, &b)[26..30], &[0x80, 0, 0, 0]);
    }
}
