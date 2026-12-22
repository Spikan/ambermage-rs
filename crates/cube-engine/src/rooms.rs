//! Shared tile, biome, gothic enemy, and pedestal definitions for THE CUBE — Act 1: The Ashen Belfry.

use crate::items::ItemId;

pub const ROOM_W: usize = 30;
pub const ROOM_H: usize = 17;
pub const TILE: i32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomTile {
    Air,
    Solid,
    Platform,       // one-way jump-through ledge (hold Down to drop!)
    Spike,
    PrismSlash,     // 45-deg '/' crystal mirror: reflects slides 90 deg (Right<->Up, Left<->Down)
    PrismBackslash, // 45-deg '\' crystal mirror: reflects slides 90 deg (Left<->Up, Right<->Down)
    KickerRight,    // One-way ski-jump ramp launching skating/sliding Cube up-right
    KickerLeft,     // One-way ski-jump ramp launching skating/sliding Cube up-left
    SlopeUpRight,   // 45-deg '/' skiable stone slope (rises right, accelerates left under Slick)
    SlopeUpLeft,    // 45-deg '\' skiable stone slope (drops right, accelerates right under Slick)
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
            name: "FROST THRESHOLD",
            sub: "SILENT CAUSEWAY ABOVE THE ASH",
            stone_dark: 0x263247,
            stone_mid: 0x384966,
            stone_hi: 0x6D87AD,
            stone_edge: 0x131B29,
            plat_top: 0x8BA3C7,
            plat_bot: 0x455878,
            mote_color: 0xD8F4FF,
            pillar_color: 0x0B101A,
        },
        1 => Biome {
            id: 1,
            name: "THE ASHEN BELFRY",
            sub: "SANCTUARY OF SILENT BELLS",
            stone_dark: 0x2A2538,
            stone_mid: 0x3D3652,
            stone_hi: 0x635982,
            stone_edge: 0x15121F,
            plat_top: 0xA87E4F,
            plat_bot: 0x5E4126,
            mote_color: 0xE8C89B,
            pillar_color: 0x0B0912,
        },
        2 => Biome {
            id: 2,
            name: "SUNKEN UNDERCROFT",
            sub: "SOOT-STAINED CISTERNS",
            stone_dark: 0x242930,
            stone_mid: 0x363D47,
            stone_hi: 0x5C6878,
            stone_edge: 0x111419,
            plat_top: 0x8F724C,
            plat_bot: 0x4F3D27,
            mote_color: 0xFF9F5A,
            pillar_color: 0x0A0D12,
        },
        3 => Biome {
            id: 3,
            name: "THE FIRST KILN",
            sub: "CRUCIBLE OF THE CHAINED WARDEN",
            stone_dark: 0x361B1F,
            stone_mid: 0x4F272B,
            stone_hi: 0x8F4639,
            stone_edge: 0x1A0B0E,
            plat_top: 0xD9783B,
            plat_bot: 0x78321D,
            mote_color: 0xFF7B29,
            pillar_color: 0x140709,
        },
        _ => Biome {
            id: 4,
            name: "HIGH SPIRE OVERLOOK",
            sub: "WINDWARD GATE TO THE UPPER KEEP",
            stone_dark: 0x282942,
            stone_mid: 0x3E4066,
            stone_hi: 0x8C96C9,
            stone_edge: 0x141524,
            plat_top: 0xC8D4F0,
            plat_bot: 0x626C94,
            mote_color: 0xE6FCFF,
            pillar_color: 0x10111F,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    AshHusk,       // Low skittering soot-beetle husk (bread-and-butter fodder)
    CenserWisp,    // Floating tarnished brass incense censer (refreshes mid-air launch!)
    ShieldAcolyte, // Hooded iron-shield sentinel (blocks front, vulnerable behind/above!)
    KilnBrute,     // Heavy ember-cracked furnace golem (telegraphed ground slam)
    KilnWarden,    // Act 1 Boss: Chained towering hollow guardian of The First Kiln
}

#[derive(Debug, Clone)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PedestalKind {
    Relic(ItemId),
    SoulOrb,
}

#[derive(Debug, Clone)]
pub struct Pedestal {
    pub x: f32,
    pub y: f32,
    pub kind: PedestalKind,
    pub price: u32,
    pub taken: bool,
    pub shop_bit: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct Urn {
    pub x: f32,
    pub y: f32,
    pub broken: bool,
}
