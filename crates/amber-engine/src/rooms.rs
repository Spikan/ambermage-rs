//! Shared tile, biome, enemy, and pedestal definitions for Amber Mage.

use crate::items::ItemId;

pub const ROOM_W: usize = 30;
pub const ROOM_H: usize = 17;
pub const TILE: i32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomTile {
    Air,
    Solid,
    Platform, // one-way jump-through ledge (hold Down to drop!)
    Spike,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Start,
    Combat,
    Treasure,
    Shop,
    Boss,
}

#[derive(Debug, Clone, Copy)]
pub struct Biome {
    pub id: u8,
    pub name: &'static str,
    pub sub: &'static str,
    pub stone_dark: u32,
    pub stone_mid: u32,
    pub stone_hi: u32,
    pub stone_edge: u32,
    pub plat_top: u32,
    pub plat_bot: u32,
    pub mote_color: u32,
    pub pillar_color: u32,
}

pub fn floor_biome(biome: u32) -> Biome {
    match ((biome.saturating_sub(1)) % 5) as u8 {
        0 => Biome {
            id: 0,
            name: "DUSK CITADEL",
            sub: "KEEP OF THE FIRST FLAME",
            stone_dark: 0x352E4D,
            stone_mid: 0x4A4169,
            stone_hi: 0x675C8E,
            stone_edge: 0x1B162B,
            plat_top: 0xC98D49,
            plat_bot: 0x7A4B24,
            mote_color: 0xFFB042,
            pillar_color: 0x0A0812,
        },
        1 => Biome {
            id: 1,
            name: "SUNKEN CRYPT",
            sub: "FLOODED CATACOMBS",
            stone_dark: 0x1B454F,
            stone_mid: 0x26636E,
            stone_hi: 0x499FA8,
            stone_edge: 0x0D2429,
            plat_top: 0x70E6D8,
            plat_bot: 0x286C75,
            mote_color: 0x8CF5FF,
            pillar_color: 0x091A1E,
        },
        2 => Biome {
            id: 2,
            name: "CLOCKWORK VAULT",
            sub: "HALL OF BRASS GEARS",
            stone_dark: 0x4A3A28,
            stone_mid: 0x6B5439,
            stone_hi: 0xB58D54,
            stone_edge: 0x241B12,
            plat_top: 0xFFD266,
            plat_bot: 0x8C6226,
            mote_color: 0xFFE26A,
            pillar_color: 0x1C140E,
        },
        3 => Biome {
            id: 3,
            name: "CINDER SANCTUM",
            sub: "VOLCANIC CRUCIBLE",
            stone_dark: 0x3D1E22,
            stone_mid: 0x5C2C2E,
            stone_hi: 0xA84E32,
            stone_edge: 0x1D0C0F,
            plat_top: 0xFF8838,
            plat_bot: 0x8A2B1D,
            mote_color: 0xFF7B29,
            pillar_color: 0x17090B,
        },
        _ => Biome {
            id: 4,
            name: "SOLAR SPIRE",
            sub: "SANCTUM OF THE SOVEREIGN",
            stone_dark: 0x2D2842,
            stone_mid: 0x4A4366,
            stone_hi: 0xE6C46A,
            stone_edge: 0x161224,
            plat_top: 0xFFF2A6,
            plat_bot: 0xB88B2E,
            mote_color: 0xFFF7B8,
            pillar_color: 0x1A1526,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    HardHat,
    Gargoyle,
    FlutterWisp,
    HopSlime,
    IronSentinel,
    PyroArchon,
    SolarSovereign,
}

#[derive(Debug, Clone)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub is_elite: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PedestalKind {
    Relic(ItemId),
    HeartPotion,
    SoulOrb,
    NovaFlask,
}

#[derive(Debug, Clone)]
pub struct Pedestal {
    pub kind: PedestalKind,
    pub x: f32,
    pub y: f32,
    pub price: u32,
    pub taken: bool,
    /// Optional persistent one-time shop purchase bit (`0..=7`).
    pub shop_bit: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct Urn {
    pub x: f32,
    pub y: f32,
    pub broken: bool,
}
