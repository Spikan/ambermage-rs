//! Stacking BOI-style arcane relics, elements, and focuses — several with
//! unmistakable Mega Man DNA homages!

use crate::font::{fill_rect, put_px, stroke_rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    /// Triple fan volley (+2 projectiles per stack)
    PrismSplit,
    /// Shots ricochet off walls & floors (Quick/rubber bounce homage)
    RicochetRune,
    /// 8-way aimable piercing razor discs! (Metal Blade homage!)
    SawbladeSigil,
    /// Orbiting emerald ward orbs blocking bullets! (Leaf Shield homage!)
    BrambleRing,
    /// Hold Fire to charge a huge piercing solar orb! (Atomic Fire homage!)
    SunfireCore,
    /// Spawns rising mini wind gusts along shots! (Air Shooter homage!)
    StormTriplet,
    /// Brief enemy & bullet time-slow pulses! (Time Stopper homage!)
    ChronoPocket,
    /// Chills & slows foes + bouncy ice arc! (Ice/Bubble homage!)
    FrostPrism,
    /// Shots explode in radial shards on impact! (Crash Bomber homage!)
    ClusterEmber,
    /// Rapid-fire casting speed & velocity!
    TwinFocus,
    /// Larger bolts & +1 base damage!
    GiantGrimoire,
    /// Bolts curve toward the nearest foe!
    SeekerWisp,
    /// +1 midair jump per stack!
    WindBoots,
    /// +2 Max HP & full heal!
    VitalChalice,
}

impl ItemId {
    pub const ALL: [ItemId; 14] = [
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
    ];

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
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            ItemId::PrismSplit => "+2 FAN VOLLEY",
            ItemId::RicochetRune => "BOUNCING BOLTS",
            ItemId::SawbladeSigil => "8-WAY PIERCING DISCS",
            ItemId::BrambleRing => "ORBITING SHIELD ORBS",
            ItemId::SunfireCore => "HOLD TO CHARGE SUN",
            ItemId::StormTriplet => "RISING WIND SPARKS",
            ItemId::ChronoPocket => "SLOWS FOES & SHOTS",
            ItemId::FrostPrism => "CHILL & SLOW HIT",
            ItemId::ClusterEmber => "SHARD EXPLOSIONS",
            ItemId::TwinFocus => "RAPID CAST + SPEED",
            ItemId::GiantGrimoire => "BIG BOLTS +1 DMG",
            ItemId::SeekerWisp => "HOMING ARCANE",
            ItemId::WindBoots => "+1 AIR JUMP",
            ItemId::VitalChalice => "+2 MAX HP + HEAL",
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
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub damage: i32,
    pub fire_cooldown: u8,
    pub shot_speed: f32,
    pub shot_size: i32,
    pub extra_shots: u8,     // from PrismSplit
    pub bounces: u8,         // from RicochetRune + FrostPrism
    pub pierce: u8,          // from SawbladeSigil
    pub sawblade: bool,      // 8-way aimable spinning discs!
    pub shield_orbs: usize,  // from BrambleRing
    pub can_charge: bool,    // from SunfireCore
    pub charge_bonus: i32,
    pub storm_sparks: u8,    // from StormTriplet
    pub chrono_level: u8,    // from ChronoPocket
    pub frost_level: u8,     // from FrostPrism
    pub cluster_level: u8,   // from ClusterEmber
    pub homing_level: u8,    // from SeekerWisp
    pub air_jumps: u8,       // from WindBoots
    pub max_hp: i32,         // from VitalChalice
}

impl Stats {
    pub fn from_items(items: &[ItemId]) -> Self {
        let mut s = Self {
            damage: 1,
            fire_cooldown: 11,
            shot_speed: 5.8,
            shot_size: 4,
            extra_shots: 0,
            bounces: 0,
            pierce: 0,
            sawblade: false,
            shield_orbs: 0,
            can_charge: false,
            charge_bonus: 0,
            storm_sparks: 0,
            chrono_level: 0,
            frost_level: 0,
            cluster_level: 0,
            homing_level: 0,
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
                ItemId::SunfireCore => {
                    s.can_charge = true;
                    s.charge_bonus += 2;
                }
                ItemId::StormTriplet => s.storm_sparks = s.storm_sparks.saturating_add(1),
                ItemId::ChronoPocket => s.chrono_level = s.chrono_level.saturating_add(1),
                ItemId::FrostPrism => {
                    s.frost_level = s.frost_level.saturating_add(1);
                    s.bounces = s.bounces.saturating_add(1);
                }
                ItemId::ClusterEmber => s.cluster_level = s.cluster_level.saturating_add(1),
                ItemId::TwinFocus => {
                    s.fire_cooldown = s.fire_cooldown.saturating_sub(3).max(4);
                    s.shot_speed = (s.shot_speed + 0.9).min(9.5);
                }
                ItemId::GiantGrimoire => {
                    s.shot_size = (s.shot_size + 2).min(10);
                    s.damage += 1;
                }
                ItemId::SeekerWisp => s.homing_level = s.homing_level.saturating_add(1),
                ItemId::WindBoots => s.air_jumps = s.air_jumps.saturating_add(1),
                ItemId::VitalChalice => s.max_hp += 2,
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
        ItemId::VitalChalice => {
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
    /// Sawblade Sigil + Prism Split -> 5-blade rapid razor fan!
    ShredderStorm,
    /// Sunfire Core + Cluster Ember -> charged blasts erupt in 8 solar shards!
    SolarNova,
    /// Frost Prism + Chrono Pocket -> near-freeze chill & extended slow pulses!
    CryoLock,
    /// Sawblade Sigil + Seeker Wisp -> aggressive homing piercing buzzsaws!
    GuidedBuzzsaw,
    /// Ricochet Rune + Cluster Ember -> bounces pop spark bursts!
    BouncingInferno,
    /// Bramble Ring + Storm Triplet -> shields fire rising wind sparks!
    AegisTempest,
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
