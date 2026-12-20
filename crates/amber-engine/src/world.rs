//! Handcrafted 6-room Opening Act built specifically for THE CUBE:
//! pure-collision air-hockey ricochet & 45° Ice Prism vertical traversal!
//!
//!   [0: THE VESTIBULE] ─► [1: PRISM GALLERY] ─► [2: SANCTUARY HUB] ─► [3: BOUNCE CORRIDOR] ─► [4: SENTINEL BRIDGE (Boss 1)]
//!                                                      ▲                                          └─ drops 45° ICE PRISM!
//!                                                      │ (vertical prism shaft!)
//!                                               [5: PRISM SHAFT] (Demo Crown!)

use crate::items::ItemId;
use crate::rooms::{
    EnemyKind, EnemySpawn, Pedestal, PedestalKind, RoomKind, RoomTile, Urn, ROOM_H, ROOM_W,
};
use crate::types::{Bumper, CrystalWall, RuneTablet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorSide {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone)]
pub struct WorldRoom {
    pub id: usize,
    pub name: &'static str,
    pub biome: u32,
    pub gx: i32,
    pub gy: i32,
    pub w: usize,
    pub h: usize,
    pub kind: RoomKind,
    pub tiles: Vec<RoomTile>,
    pub door_l: bool,
    pub door_r: bool,
    pub door_u: bool,
    pub door_d: bool,
    pub door_l_row: usize,
    pub door_r_row: usize,
    pub door_u_col: usize,
    pub door_d_col: usize,
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<EnemySpawn>,
    pub bumpers: Vec<Bumper>,
    pub crystals: Vec<CrystalWall>,
    pub tablets: Vec<RuneTablet>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<Urn>,
    pub shrine: Option<(f32, f32)>,
    pub merchant: Option<(f32, f32)>,
    pub torches: Vec<(i32, i32)>,
    pub boss_id: Option<u8>,
    pub boss_name: &'static str,
}

fn fill_sz(tiles: &mut [RoomTile], rw: usize, rh: usize, x0: usize, y0: usize, x1: usize, y1: usize, t: RoomTile) {
    for y in y0..=y1.min(rh - 1) {
        for x in x0..=x1.min(rw - 1) {
            tiles[y * rw + x] = t;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn base_box(
    rw: usize,
    rh: usize,
    dl: bool,
    dr: bool,
    du: bool,
    dd: bool,
    lr: usize,
    rr: usize,
    uc: usize,
    dc: usize,
) -> Vec<RoomTile> {
    let mut tiles = vec![RoomTile::Air; rw * rh];
    for x in 0..rw {
        tiles[x] = RoomTile::Solid;
        tiles[rw + x] = RoomTile::Solid;
        tiles[(rh - 2) * rw + x] = RoomTile::Solid;
        tiles[(rh - 1) * rw + x] = RoomTile::Solid;
    }
    for y in 0..rh {
        tiles[y * rw] = RoomTile::Solid;
        tiles[y * rw + (rw - 1)] = RoomTile::Solid;
    }
    if dl {
        for y in lr..=(lr + 3).min(rh - 3) {
            tiles[y * rw] = RoomTile::Air;
            tiles[y * rw + 1] = RoomTile::Air;
        }
    }
    if dr {
        for y in rr..=(rr + 3).min(rh - 3) {
            tiles[y * rw + (rw - 1)] = RoomTile::Air;
            tiles[y * rw + (rw - 2)] = RoomTile::Air;
        }
    }
    if du {
        for x in uc..=(uc + 3).min(rw - 2) {
            for y in 0..=3 { tiles[y * rw + x] = RoomTile::Air; }
        }
    }
    if dd {
        for x in dc..=(dc + 3).min(rw - 2) {
            tiles[(rh - 2) * rw + x] = RoomTile::Platform;
            tiles[(rh - 1) * rw + x] = RoomTile::Air;
        }
    }
    tiles
}

pub fn build_world() -> Vec<WorldRoom> {
    // 0: THE VESTIBULE — Quiet cold-open moonlit bridge! ZERO enemies, ZERO locked-gate clutter!
    // Teaches MOVE -> READ TABLET -> SLIDE right through a 1x cracked Crystal Wall!
    let mut r0_t = base_box(ROOM_W, ROOM_H, false, true, false, false, 11, 11, 13, 13);
    fill_sz(&mut r0_t, ROOM_W, ROOM_H, 22, 6, 25, 6, RoomTile::Platform);
    let r0 = WorldRoom {
        id: 0,
        name: "THE VESTIBULE",
        biome: 1,
        gx: 0,
        gy: 0,
        w: ROOM_W,
        h: ROOM_H,
        kind: RoomKind::Start,
        tiles: r0_t,
        door_l: false, door_r: true, door_u: false, door_d: false,
        door_l_row: 11, door_r_row: 11, door_u_col: 13, door_d_col: 13,
        cleared: true,
        visited: true,
        spawns: Vec::new(),
        bumpers: Vec::new(),
        crystals: vec![CrystalWall {
            id: 0,
            x: 344.0,
            y: 240.0,
            w: 18.0,
            h: 64.0,
            req_combo: 1, // Breaks on first slide — instant joyful teach!
            broken: false,
            shake: 0,
        }],
        tablets: vec![RuneTablet {
            x: 156.0,
            y: 240.0,
            flag_bit: 1,
            lines: vec![
                "Oh? A warm cathedral? Why did I walk in here?",
                "Wait... these runes say to slide? Into crystals?",
                "Sure? Okay? Sounds totally safe? Let's go?",
            ],
        }],
        pedestals: Vec::new(),
        urns: vec![
            Urn { x: 240.0, y: 240.0, broken: false },
            Urn { x: 266.0, y: 240.0, broken: false },
        ],
        shrine: None,
        merchant: None,
        torches: vec![(84, 152), (240, 146), (402, 152)],
        boss_id: None,
        boss_name: "",
    };

    // 1: PRISM GALLERY — Safe wide ricochet playground! Bumpers + 1 gentle HopSlime + 2x Crystal coin vault!
    let mut r1_t = base_box(ROOM_W, ROOM_H, true, true, false, false, 11, 11, 13, 13);
    fill_sz(&mut r1_t, ROOM_W, ROOM_H, 8, 11, 13, 11, RoomTile::Platform);
    fill_sz(&mut r1_t, ROOM_W, ROOM_H, 17, 10, 22, 10, RoomTile::Platform);
    fill_sz(&mut r1_t, ROOM_W, ROOM_H, 10, 6, 19, 6, RoomTile::Platform);
    let r1 = WorldRoom {
        id: 1,
        name: "PRISM GALLERY",
        biome: 1,
        gx: 1,
        gy: 0,
        w: ROOM_W,
        h: ROOM_H,
        kind: RoomKind::Combat,
        tiles: r1_t,
        door_l: true, door_r: true, door_u: false, door_d: false,
        door_l_row: 11, door_r_row: 11, door_u_col: 13, door_d_col: 13,
        cleared: false,
        visited: false,
        spawns: vec![EnemySpawn { kind: EnemyKind::HopSlime, x: 300.0, y: 240.0, is_elite: false }],
        bumpers: vec![
            Bumper { x: 168.0, y: 186.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 320.0, y: 132.0, r: 12.0, hit_flash: 0 },
        ],
        crystals: vec![CrystalWall {
            id: 1,
            x: 136.0,
            y: 96.0,
            w: 16.0,
            h: 48.0,
            req_combo: 2, // Optional bonus vault rewarding 2x ricochet combo!
            broken: false,
            shake: 0,
        }],
        tablets: Vec::new(),
        pedestals: Vec::new(),
        urns: vec![
            Urn { x: 176.0, y: 96.0, broken: false },
            Urn { x: 202.0, y: 96.0, broken: false },
            Urn { x: 228.0, y: 96.0, broken: false },
        ],
        shrine: None,
        merchant: None,
        torches: vec![(92, 134), (240, 128), (388, 134)],
        boss_id: None,
        boss_name: "",
    };

    // 2: SANCTUARY HUB — Dirtmouth-style quiet refuge AFTER onboarding!
    // Emerald Save Shrine + Hooded Merchant Pilgrim + lofty upper doorway to PRISM SHAFT!
    let mut r2_t = base_box(ROOM_W, ROOM_H, true, true, true, false, 11, 11, 13, 13);
    // Deliberately high single ledge so upward PRISM SHAFT teases the 45° Ice Prism (no normal jump reaches y=0!)
    fill_sz(&mut r2_t, ROOM_W, ROOM_H, 10, 11, 19, 11, RoomTile::Platform);
    fill_sz(&mut r2_t, ROOM_W, ROOM_H, 12, 7, 17, 7, RoomTile::Platform);
    let r2 = WorldRoom {
        id: 2,
        name: "SANCTUARY HUB",
        biome: 1,
        gx: 2,
        gy: 0,
        w: ROOM_W,
        h: ROOM_H,
        kind: RoomKind::Start,
        tiles: r2_t,
        door_l: true, door_r: true, door_u: true, door_d: false,
        door_l_row: 11, door_r_row: 11, door_u_col: 13, door_d_col: 13,
        cleared: true,
        visited: false,
        spawns: Vec::new(),
        bumpers: vec![Bumper { x: 240.0, y: 152.0, r: 10.0, hit_flash: 0 }],
        crystals: Vec::new(),
        tablets: vec![RuneTablet {
            x: 196.0,
            y: 240.0,
            flag_bit: 2,
            lines: vec![
                "Tall shaft up there? Way too smooth to climb?",
                "Maybe the armor person east drops spikes?",
            ],
        }],
        pedestals: vec![
            Pedestal { x: 334.0, y: 240.0, kind: PedestalKind::SoulOrb, price: 10, taken: false, shop_bit: None },
            Pedestal { x: 374.0, y: 240.0, kind: PedestalKind::Relic(ItemId::VitalChalice), price: 22, taken: false, shop_bit: Some(0) },
        ],
        urns: Vec::new(),
        shrine: Some((118.0, 240.0)),
        merchant: Some((294.0, 240.0)),
        torches: vec![(76, 146), (240, 128), (410, 146)],
        boss_id: None,
        boss_name: "",
    };

    // 3: BOUNCE CORRIDOR — Wide 44×17 scrolling high-speed ricochet hall!
    let rw3 = 44;
    let mut r3_t = base_box(rw3, ROOM_H, true, true, false, false, 11, 11, 20, 20);
    // Safe spike pits to slide-jump or pogo-bounce across
    fill_sz(&mut r3_t, rw3, ROOM_H, 13, 14, 16, 14, RoomTile::Spike);
    fill_sz(&mut r3_t, rw3, ROOM_H, 27, 14, 30, 14, RoomTile::Spike);
    fill_sz(&mut r3_t, rw3, ROOM_H, 11, 11, 18, 11, RoomTile::Platform);
    fill_sz(&mut r3_t, rw3, ROOM_H, 25, 11, 32, 11, RoomTile::Platform);
    fill_sz(&mut r3_t, rw3, ROOM_H, 18, 7, 25, 7, RoomTile::Platform);
    // Overhead bumper ceiling wall for ricochet bank shots
    fill_sz(&mut r3_t, rw3, ROOM_H, 19, 2, 24, 3, RoomTile::Solid);
    let r3 = WorldRoom {
        id: 3,
        name: "BOUNCE CORRIDOR",
        biome: 1,
        gx: 3,
        gy: 0,
        w: rw3,
        h: ROOM_H,
        kind: RoomKind::Combat,
        tiles: r3_t,
        door_l: true, door_r: true, door_u: false, door_d: false,
        door_l_row: 11, door_r_row: 11, door_u_col: 20, door_d_col: 20,
        cleared: false,
        visited: false,
        spawns: vec![
            EnemySpawn { kind: EnemyKind::HardHat, x: 230.0, y: 176.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::HopSlime, x: 356.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::Gargoyle, x: 520.0, y: 176.0, is_elite: false },
        ],
        bumpers: vec![
            Bumper { x: 238.0, y: 138.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 352.0, y: 156.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 468.0, y: 138.0, r: 12.0, hit_flash: 0 },
        ],
        crystals: vec![CrystalWall {
            id: 2,
            x: 344.0,
            y: 112.0,
            w: 16.0,
            h: 48.0,
            req_combo: 2,
            broken: false,
            shake: 0,
        }],
        tablets: Vec::new(),
        pedestals: vec![Pedestal {
            x: 382.0,
            y: 112.0,
            kind: PedestalKind::Relic(ItemId::SwiftMantle),
            price: 0,
            taken: false,
            shop_bit: None,
        }],
        urns: vec![
            Urn { x: 116.0, y: 240.0, broken: false },
            Urn { x: 608.0, y: 240.0, broken: false },
        ],
        shrine: None,
        merchant: None,
        torches: vec![(84, 146), (228, 128), (352, 128), (478, 128), (618, 146)],
        boss_id: None,
        boss_name: "",
    };

    // 4: SENTINEL BRIDGE (Boss 1: Iron Sentinel!) — Clean arena with corner aerial bumpers!
    let mut r4_t = base_box(ROOM_W, ROOM_H, true, false, false, false, 11, 11, 13, 13);
    fill_sz(&mut r4_t, ROOM_W, ROOM_H, 5, 11, 9, 11, RoomTile::Platform);
    fill_sz(&mut r4_t, ROOM_W, ROOM_H, 20, 11, 24, 11, RoomTile::Platform);
    let r4 = WorldRoom {
        id: 4,
        name: "SENTINEL BRIDGE",
        biome: 1,
        gx: 4,
        gy: 0,
        w: ROOM_W,
        h: ROOM_H,
        kind: RoomKind::Boss,
        tiles: r4_t,
        door_l: true, door_r: false, door_u: false, door_d: false,
        door_l_row: 11, door_r_row: 11, door_u_col: 13, door_d_col: 13,
        cleared: false,
        visited: false,
        spawns: vec![EnemySpawn { kind: EnemyKind::IronSentinel, x: 344.0, y: 240.0, is_elite: false }],
        bumpers: vec![
            Bumper { x: 84.0, y: 88.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 396.0, y: 88.0, r: 12.0, hit_flash: 0 },
        ],
        crystals: Vec::new(),
        tablets: Vec::new(),
        pedestals: Vec::new(),
        urns: Vec::new(),
        shrine: None,
        merchant: None,
        torches: vec![(84, 146), (240, 132), (396, 146)],
        boss_id: Some(0),
        boss_name: "IRON SENTINEL",
    };

    // 5: PRISM SHAFT (30×28 tall vertical showcase!) — Directly above SANCTUARY HUB!
    // Use your newly unlocked 45° ICE PRISM to ricochet horizontal speed STRAIGHT UP to the Skylight Crown!
    let rh5 = 28;
    let mut r5_t = base_box(ROOM_W, rh5, false, false, false, true, 22, 22, 13, 13);
    // Ascending bounce platforms + side bumpers
    fill_sz(&mut r5_t, ROOM_W, rh5, 9, 23, 20, 23, RoomTile::Platform);
    fill_sz(&mut r5_t, ROOM_W, rh5, 6, 18, 13, 18, RoomTile::Platform);
    fill_sz(&mut r5_t, ROOM_W, rh5, 17, 15, 24, 15, RoomTile::Platform);
    fill_sz(&mut r5_t, ROOM_W, rh5, 8, 10, 21, 10, RoomTile::Platform);
    fill_sz(&mut r5_t, ROOM_W, rh5, 11, 6, 18, 6, RoomTile::Platform);
    let r5 = WorldRoom {
        id: 5,
        name: "PRISM SHAFT",
        biome: 5,
        gx: 2,
        gy: -1,
        w: ROOM_W,
        h: rh5,
        kind: RoomKind::Treasure,
        tiles: r5_t,
        door_l: false, door_r: false, door_u: false, door_d: true,
        door_l_row: 22, door_r_row: 22, door_u_col: 13, door_d_col: 13,
        cleared: true,
        visited: false,
        spawns: vec![EnemySpawn { kind: EnemyKind::FlutterWisp, x: 240.0, y: 210.0, is_elite: false }],
        bumpers: vec![
            Bumper { x: 84.0, y: 312.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 396.0, y: 256.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 240.0, y: 196.0, r: 12.0, hit_flash: 0 },
        ],
        crystals: Vec::new(),
        tablets: vec![RuneTablet {
            x: 112.0,
            y: 416.0,
            flag_bit: 3,
            lines: vec![
                "Press C or Right-Click to pop Frost Spikes?",
                "Stick to walls, then aim right up to the top?",
            ],
        }],
        pedestals: vec![Pedestal {
            x: 240.0,
            y: 96.0,
            kind: PedestalKind::Relic(ItemId::StormCrown),
            price: 0,
            taken: false,
            shop_bit: None,
        }],
        urns: vec![
            Urn { x: 146.0, y: 96.0, broken: false },
            Urn { x: 334.0, y: 96.0, broken: false },
        ],
        shrine: None,
        merchant: None,
        torches: vec![(84, 340), (396, 340), (84, 196), (396, 196), (240, 82)],
        boss_id: None,
        boss_name: "",
    };

    vec![r0, r1, r2, r3, r4, r5]
}
