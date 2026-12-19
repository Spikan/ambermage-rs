//! 28 stacking BOI-style arcane relics, elements, and focuses with rarity tiers,
//! Mega Man homages, risk-reward tradeoffs, and 8 named synergies!

use crate::font::{fill_rect, put_px, stroke_rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    Common,
    Rare,
    Mythic,
}

impl Rarity {
    pub fn color(self) -> u32 {
        match self {
            Rarity::Common => 0xC8D4E8,
            Rarity::Rare => 0x62C8FF,
            Rarity::Mythic => 0xFFD23F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    // --- Original 14 ---
    PrismSplit,
    RicochetRune,
    SawbladeSigil,
    BrambleRing,
    SunfireCore,
    StormTriplet,
    ChronoPocket,
    FrostPrism,
    ClusterEmber,
    TwinFocus,
    GiantGrimoire,
    SeekerWisp,
    WindBoots,
    VitalChalice,
    // --- 14 New Relics (variety, tradeoffs, lightning, vampiric, economy!) ---
    ChainSpark,
    GlassLantern,
    GildedCoin,
    VampChalice,
    EmberDash,
    SwiftMantle,
    IronBuckler,
    HeavyBoulder,
    MirrorShard,
    LuckyCharm,
    ArcaneBloom,
    PhoenixFeather,
    VoidSiphon,
    StormCrown,
}

impl ItemId {
    pub const ALL: [ItemId; 28] = [
        ItemId::PrismSplit,
        ItemId::RicochetRune,
        ItemId::SawbladeSigil,
        ItemId::BrambleRing,
        ItemId::SunfireCore,
        ItemId::StormTriplet,
        ItemId::ChronoPocket,
        ItemId::FrostPrism,
        ItemId::ClusterEmber,
        ItemId::TwinFocus,
        ItemId::GiantGrimoire,
        ItemId::SeekerWisp,
        ItemId::WindBoots,
        ItemId::VitalChalice,
        ItemId::ChainSpark,
        ItemId::GlassLantern,
        ItemId::GildedCoin,
        ItemId::VampChalice,
        ItemId::EmberDash,
        ItemId::SwiftMantle,
        ItemId::IronBuckler,
        ItemId::HeavyBoulder,
        ItemId::MirrorShard,
        ItemId::LuckyCharm,
        ItemId::ArcaneBloom,
        ItemId::PhoenixFeather,
        ItemId::VoidSiphon,
        ItemId::StormCrown,
    ];

    pub fn rarity(self) -> Rarity {
        match self {
            ItemId::TwinFocus
            | ItemId::VitalChalice
            | ItemId::WindBoots
            | ItemId::RicochetRune
            | ItemId::FrostPrism
            | ItemId::EmberDash
            | ItemId::SwiftMantle
            | ItemId::IronBuckler
            | ItemId::LuckyCharm
            | ItemId::StormTriplet => Rarity::Common,

            ItemId::ArcaneBloom | ItemId::PhoenixFeather | ItemId::StormCrown => Rarity::Mythic,

            _ => Rarity::Rare,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ItemId::PrismSplit => "PRISM SPLIT",
            ItemId::RicochetRune => "RICOCHET RUNE",
            ItemId::SawbladeSigil => "SAWBLADE SIGIL",
            ItemId::BrambleRing => "BRAMBLE RING",
            ItemId::SunfireCore => "SUNFIRE CORE",
            ItemId::StormTriplet => "STORM TRIPLET",
            ItemId::ChronoPocket => "CHRONO POCKET",
            ItemId::FrostPrism => "FROST PRISM",
            ItemId::ClusterEmber => "CLUSTER EMBER",
            ItemId::TwinFocus => "TWIN FOCUS",
            ItemId::GiantGrimoire => "GIANT GRIMOIRE",
            ItemId::SeekerWisp => "SEEKER WISP",
            ItemId::WindBoots => "WIND BOOTS",
            ItemId::VitalChalice => "VITAL CHALICE",
            ItemId::ChainSpark => "CHAIN SPARK",
            ItemId::GlassLantern => "GLASS LANTERN",
            ItemId::GildedCoin => "GILDED COIN",
            ItemId::VampChalice => "VAMP CHALICE",
            ItemId::EmberDash => "EMBER DASH",
            ItemId::SwiftMantle => "SWIFT MANTLE",
            ItemId::IronBuckler => "IRON BUCKLER",
            ItemId::HeavyBoulder => "HEAVY BOULDER",
            ItemId::MirrorShard => "MIRROR SHARD",
            ItemId::LuckyCharm => "LUCKY CHARM",
            ItemId::ArcaneBloom => "ARCANE BLOOM",
            ItemId::PhoenixFeather => "PHOENIX FEATHER",
            ItemId::VoidSiphon => "VOID SIPHON",
            ItemId::StormCrown => "STORM CROWN",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            ItemId::PrismSplit => "+2 FAN VOLLEY",
            ItemId::RicochetRune => "BOUNCING BOLTS",
            ItemId::SawbladeSigil => "8-WAY PIERCING DISCS",
            ItemId::BrambleRing => "ORBITING SHIELD ORBS",
            ItemId::SunfireCore => "AUTO-CHARGES SUNBLAST",
            ItemId::StormTriplet => "RISING WIND SPARKS",
            ItemId::ChronoPocket => "SLOWS FOES & SHOTS",
            ItemId::FrostPrism => "CHILL & SLOW + BOUNCE",
            ItemId::ClusterEmber => "SHARD EXPLOSIONS",
            ItemId::TwinFocus => "RAPID CAST + SPEED",
            ItemId::GiantGrimoire => "BIG BOLTS +1 DMG",
            ItemId::SeekerWisp => "HOMING ARCANE",
            ItemId::WindBoots => "+1 AIR JUMP",
            ItemId::VitalChalice => "+2 MAX HP + HEAL",
            ItemId::ChainSpark => "HITS ARC LIGHTNING",
            ItemId::GlassLantern => "+3 DMG, -2 MAX HP",
            ItemId::GildedCoin => "+1 DMG PER 15G (CAP 3)",
            ItemId::VampChalice => "6 KILLS HEALS +1 HP",
            ItemId::EmberDash => "DASH DROPS FIRE COALS",
            ItemId::SwiftMantle => "FASTER MOVE & DASH",
            ItemId::IronBuckler => "+2 SHIELD HEARTS",
            ItemId::HeavyBoulder => "+2 DMG +2 PIERCE BIG",
            ItemId::MirrorShard => "EXTRA REAR SHOT",
            ItemId::LuckyCharm => "2X COIN & HEART DROPS",
            ItemId::ArcaneBloom => "4-WAY CROSS VOLLEY",
            ItemId::PhoenixFeather => "REVIVE ONCE AT 4 HP",
            ItemId::VoidSiphon => "BOSS KILL: +2 SHIELDS",
            ItemId::StormCrown => "+DMG +SPD +JMP +BNC",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            ItemId::PrismSplit => 0xFF7BE5,
            ItemId::RicochetRune => 0xFFE259,
            ItemId::SawbladeSigil => 0xD8E8FF,
            ItemId::BrambleRing => 0x57E37A,
            ItemId::SunfireCore => 0xFF6B2B,
            ItemId::StormTriplet => 0x7CF3FF,
            ItemId::ChronoPocket => 0xC69CFF,
            ItemId::FrostPrism => 0x59C8FF,
            ItemId::ClusterEmber => 0xFF4F5E,
            ItemId::TwinFocus => 0xFFCF56,
            ItemId::GiantGrimoire => 0xD96C2C,
            ItemId::SeekerWisp => 0x9EFFE2,
            ItemId::WindBoots => 0xA4F5FF,
            ItemId::VitalChalice => 0xFF5A8A,
            ItemId::ChainSpark => 0x6EF7FF,
            ItemId::GlassLantern => 0xFF9F43,
            ItemId::GildedCoin => 0xFFD23F,
            ItemId::VampChalice => 0xC92A4C,
            ItemId::EmberDash => 0xFF7B29,
            ItemId::SwiftMantle => 0x70FFCF,
            ItemId::IronBuckler => 0x7BB8FF,
            ItemId::HeavyBoulder => 0xB89F82,
            ItemId::MirrorShard => 0xE6D8FF,
            ItemId::LuckyCharm => 0x57F287,
            ItemId::ArcaneBloom => 0xFF9CF0,
            ItemId::PhoenixFeather => 0xFFF275,
            ItemId::VoidSiphon => 0xA66BFF,
            ItemId::StormCrown => 0xFFE97D,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub damage: i32,
    pub fire_cooldown: u8,
    pub shot_speed: f32,
    pub shot_size: i32,
    pub move_speed: f32,
    pub dash_cd: u8,
    pub extra_shots: u8,
    pub bounces: u8,
    pub pierce: u8,
    pub sawblade: bool,
    pub shield_orbs: usize,
    pub sunfire_level: u8,
    pub storm_sparks: u8,
    pub chrono_level: u8,
    pub frost_level: u8,
    pub cluster_level: u8,
    pub homing_level: u8,
    pub chain_level: u8,
    pub gilded_level: u8,
    pub vamp_level: u8,
    pub ember_dash: u8,
    pub mirror_shot: bool,
    pub lucky_level: u8,
    pub arcane_bloom: bool,
    pub void_siphon: u8,
    pub air_jumps: u8,
    pub max_hp: i32,
}

impl Stats {
    pub fn from_items(items: &[ItemId]) -> Self {
        let mut s = Self {
            damage: 1,
            fire_cooldown: 11,
            shot_speed: 5.8,
            shot_size: 4,
            move_speed: 2.45,
            dash_cd: 24,
            extra_shots: 0,
            bounces: 0,
            pierce: 0,
            sawblade: false,
            shield_orbs: 0,
            sunfire_level: 0,
            storm_sparks: 0,
            chrono_level: 0,
            frost_level: 0,
            cluster_level: 0,
            homing_level: 0,
            chain_level: 0,
            gilded_level: 0,
            vamp_level: 0,
            ember_dash: 0,
            mirror_shot: false,
            lucky_level: 0,
            arcane_bloom: false,
            void_siphon: 0,
            air_jumps: 0,
            max_hp: 8,
        };
        for &it in items {
            match it {
                ItemId::PrismSplit => s.extra_shots = s.extra_shots.saturating_add(2),
                ItemId::RicochetRune => s.bounces = s.bounces.saturating_add(2),
                ItemId::SawbladeSigil => {
                    s.sawblade = true;
                    s.pierce = s.pierce.saturating_add(2);
                }
                ItemId::BrambleRing => s.shield_orbs = (s.shield_orbs + 2).min(8),
                ItemId::SunfireCore => s.sunfire_level = s.sunfire_level.saturating_add(1),
                ItemId::StormTriplet => s.storm_sparks = s.storm_sparks.saturating_add(1),
                ItemId::ChronoPocket => s.chrono_level = s.chrono_level.saturating_add(1),
                ItemId::FrostPrism => {
                    s.frost_level = s.frost_level.saturating_add(1);
                    s.bounces = s.bounces.saturating_add(1);
                }
                ItemId::ClusterEmber => s.cluster_level = s.cluster_level.saturating_add(1),
                ItemId::TwinFocus => {
                    s.fire_cooldown = s.fire_cooldown.saturating_sub(2).max(6);
                    s.shot_speed = (s.shot_speed + 0.8).min(9.2);
                }
                ItemId::GiantGrimoire => {
                    s.shot_size = (s.shot_size + 2).min(11);
                    s.damage += 1;
                }
                ItemId::SeekerWisp => s.homing_level = s.homing_level.saturating_add(1),
                ItemId::WindBoots => s.air_jumps = s.air_jumps.saturating_add(1),
                ItemId::VitalChalice => s.max_hp += 2,
                ItemId::ChainSpark => s.chain_level = s.chain_level.saturating_add(1),
                ItemId::GlassLantern => {
                    s.damage += 3;
                    s.max_hp = (s.max_hp - 2).max(2);
                }
                ItemId::GildedCoin => s.gilded_level = s.gilded_level.saturating_add(1),
                ItemId::VampChalice => s.vamp_level = s.vamp_level.saturating_add(1),
                ItemId::EmberDash => s.ember_dash = s.ember_dash.saturating_add(1),
                ItemId::SwiftMantle => {
                    s.move_speed = (s.move_speed + 0.45).min(3.8);
                    s.dash_cd = s.dash_cd.saturating_sub(6).max(10);
                }
                ItemId::IronBuckler => {} // grants +2 soul_hp on pickup!
                ItemId::HeavyBoulder => {
                    s.damage += 2;
                    s.pierce = s.pierce.saturating_add(2);
                    s.shot_size = (s.shot_size + 4).min(14);
                    s.shot_speed = (s.shot_speed - 0.8).max(3.6);
                }
                ItemId::MirrorShard => s.mirror_shot = true,
                ItemId::LuckyCharm => s.lucky_level = s.lucky_level.saturating_add(1),
                ItemId::ArcaneBloom => s.arcane_bloom = true,
                ItemId::PhoenixFeather => {} // tracked via revive counter
                ItemId::VoidSiphon => s.void_siphon = s.void_siphon.saturating_add(1),
                ItemId::StormCrown => {
                    s.damage += 1;
                    s.fire_cooldown = s.fire_cooldown.saturating_sub(2).max(6);
                    s.air_jumps = s.air_jumps.saturating_add(1);
                    s.bounces = s.bounces.saturating_add(1);
                }
            }
        }
        s
    }
}

/// Draw a crisp 10x10 pixel icon for a relic on pedestals or the top HUD strip.
pub fn draw_item_icon(fb: &mut [u32], x: i32, y: i32, id: ItemId) {
    let col = id.color();
    fill_rect(fb, x, y, 10, 10, 0x101321);
    stroke_rect(fb, x, y, 10, 10, col);
    match id {
        ItemId::SawbladeSigil => {
            fill_rect(fb, x + 3, y + 3, 4, 4, col);
            put_px(fb, x + 4, y + 2, 0xFFFFFF);
            put_px(fb, x + 5, y + 7, 0xFFFFFF);
            put_px(fb, x + 2, y + 5, 0xFFFFFF);
            put_px(fb, x + 7, y + 4, 0xFFFFFF);
            put_px(fb, x + 4, y + 4, 0x20283D);
        }
        ItemId::BrambleRing => {
            put_px(fb, x + 4, y + 2, col);
            put_px(fb, x + 5, y + 2, col);
            put_px(fb, x + 2, y + 5, col);
            put_px(fb, x + 7, y + 5, col);
            put_px(fb, x + 4, y + 7, col);
            put_px(fb, x + 5, y + 7, col);
            fill_rect(fb, x + 4, y + 4, 2, 2, 0xD8FFDF);
        }
        ItemId::SunfireCore => {
            fill_rect(fb, x + 3, y + 3, 4, 4, col);
            fill_rect(fb, x + 4, y + 4, 2, 2, 0xFFF7B8);
            put_px(fb, x + 4, y + 1, 0xFFD23F);
            put_px(fb, x + 5, y + 8, 0xFFD23F);
            put_px(fb, x + 1, y + 5, 0xFFD23F);
            put_px(fb, x + 8, y + 4, 0xFFD23F);
        }
        ItemId::ChainSpark => {
            put_px(fb, x + 5, y + 2, 0xFFFFFF);
            put_px(fb, x + 4, y + 3, col);
            put_px(fb, x + 3, y + 4, 0xFFFFFF);
            fill_rect(fb, x + 3, y + 5, 4, 1, col);
            put_px(fb, x + 5, y + 6, col);
            put_px(fb, x + 4, y + 7, 0xFFFFFF);
        }
        ItemId::ChronoPocket => {
            fill_rect(fb, x + 3, y + 3, 4, 4, 0xEDE0FF);
            put_px(fb, x + 4, y + 3, 0x2D1B4E);
            put_px(fb, x + 5, y + 5, 0x2D1B4E);
            fill_rect(fb, x + 4, y + 1, 2, 1, 0xFFD23F);
        }
        ItemId::PrismSplit => {
            put_px(fb, x + 2, y + 5, col);
            fill_rect(fb, x + 4, y + 4, 2, 2, 0xFFFFFF);
            put_px(fb, x + 7, y + 2, col);
            put_px(fb, x + 7, y + 5, col);
            put_px(fb, x + 7, y + 8, col);
        }
        ItemId::ArcaneBloom => {
            fill_rect(fb, x + 4, y + 2, 2, 6, col);
            fill_rect(fb, x + 2, y + 4, 6, 2, col);
            fill_rect(fb, x + 4, y + 4, 2, 2, 0xFFFFFF);
        }
        ItemId::PhoenixFeather => {
            put_px(fb, x + 6, y + 2, 0xFFFFFF);
            fill_rect(fb, x + 4, y + 3, 3, 2, col);
            fill_rect(fb, x + 3, y + 5, 3, 2, 0xFF7B29);
            put_px(fb, x + 2, y + 7, 0xFF4757);
        }
        ItemId::StormCrown => {
            fill_rect(fb, x + 2, y + 5, 6, 3, col);
            put_px(fb, x + 2, y + 3, col);
            put_px(fb, x + 4, y + 2, 0xFFFFFF);
            put_px(fb, x + 5, y + 2, 0xFFFFFF);
            put_px(fb, x + 7, y + 3, col);
        }
        ItemId::VitalChalice | ItemId::VampChalice => {
            fill_rect(fb, x + 2, y + 3, 6, 3, col);
            fill_rect(fb, x + 3, y + 6, 4, 1, col);
            fill_rect(fb, x + 4, y + 7, 2, 1, 0xFFD23F);
            put_px(fb, x + 3, y + 3, 0xFFFFFF);
        }
        _ => {
            fill_rect(fb, x + 3, y + 3, 4, 4, col);
            put_px(fb, x + 3, y + 3, 0xFFFFFF);
        }
    }
}

/// Named BOI-style synergies unlocked automatically by combining relic pairs!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Synergy {
    ShredderStorm,
    SolarNova,
    CryoLock,
    GuidedBuzzsaw,
    BouncingInferno,
    AegisTempest,
    Thunderbolt,
    GoldenWrath,
}

impl Synergy {
    pub fn name(self) -> &'static str {
        match self {
            Synergy::ShredderStorm => "SHREDDER STORM",
            Synergy::SolarNova => "SOLAR NOVA",
            Synergy::CryoLock => "CRYO LOCK",
            Synergy::GuidedBuzzsaw => "GUIDED BUZZSAW",
            Synergy::BouncingInferno => "BOUNCING INFERNO",
            Synergy::AegisTempest => "AEGIS TEMPEST",
            Synergy::Thunderbolt => "THUNDERBOLT",
            Synergy::GoldenWrath => "GOLDEN WRATH",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Synergy::ShredderStorm => "5-BLADE RAZOR FAN",
            Synergy::SolarNova => "8-SHARD SUN BURST",
            Synergy::CryoLock => "DEEP FREEZE SLOW",
            Synergy::GuidedBuzzsaw => "SEEKING SAWBLADES",
            Synergy::BouncingInferno => "EXPLOSIVE BOUNCES",
            Synergy::AegisTempest => "SHIELD WIND SPARKS",
            Synergy::Thunderbolt => "SUPER CHAIN LIGHTNING",
            Synergy::GoldenWrath => "2X GOLD DAMAGE & LOOT",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Synergy::ShredderStorm => 0xE8F6FF,
            Synergy::SolarNova => 0xFFD23F,
            Synergy::CryoLock => 0x7CF3FF,
            Synergy::GuidedBuzzsaw => 0x9EFFE2,
            Synergy::BouncingInferno => 0xFF6B2B,
            Synergy::AegisTempest => 0x57E37A,
            Synergy::Thunderbolt => 0x6EF7FF,
            Synergy::GoldenWrath => 0xFFE97D,
        }
    }

    pub fn detect_all(items: &[ItemId]) -> Vec<Synergy> {
        let has = |id: ItemId| items.contains(&id);
        let mut out = Vec::new();
        if has(ItemId::SawbladeSigil) && has(ItemId::PrismSplit) { out.push(Synergy::ShredderStorm); }
        if has(ItemId::SunfireCore) && has(ItemId::ClusterEmber) { out.push(Synergy::SolarNova); }
        if has(ItemId::FrostPrism) && has(ItemId::ChronoPocket) { out.push(Synergy::CryoLock); }
        if has(ItemId::SawbladeSigil) && has(ItemId::SeekerWisp) { out.push(Synergy::GuidedBuzzsaw); }
        if has(ItemId::RicochetRune) && has(ItemId::ClusterEmber) { out.push(Synergy::BouncingInferno); }
        if has(ItemId::BrambleRing) && has(ItemId::StormTriplet) { out.push(Synergy::AegisTempest); }
        if has(ItemId::ChainSpark) && has(ItemId::StormTriplet) { out.push(Synergy::Thunderbolt); }
        if has(ItemId::GildedCoin) && has(ItemId::LuckyCharm) { out.push(Synergy::GoldenWrath); }
        out
    }
}

pub fn draw_coin_icon(fb: &mut [u32], cx: i32, cy: i32, tick: u32) {
    let narrow = (tick / 8) % 4 == 2;
    let w = if narrow { 3 } else { 7 };
    fill_rect(fb, cx - w / 2 - 1, cy - 4, w + 2, 9, 0x1A1008);
    fill_rect(fb, cx - w / 2, cy - 3, w, 7, 0xFFC933);
    if !narrow {
        fill_rect(fb, cx - 1, cy - 2, 2, 5, 0xFFF5A8);
        put_px(fb, cx, cy, 0xE68A17);
    }
}
