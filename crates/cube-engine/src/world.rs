//! Handcrafted 25-room non-linear Act 1: **THE ASHEN BELFRY** for `THE CUBE`.
//!
//! Paced after *Hollow Knight* (Forgotten Crossroads) and *Castlevania: Aria/Symphony*:
//! - Silent snowy arrival (`Frost Causeway` → `Ruined Gatehouse` → `Silent Narthex`)
//! - Soaring central vertical crossroads (`Upper` & `Lower Belfry Shaft`)
//! - Peaceful `Cryo Sanctuary` (Save Font) & `Candle Nook` (Merchant Pilgrim)
//! - Upper Bell-Walk loop (`Broken Clerestory` → `Bell-Rope Crossing` → `Weeping Chapel`
//!   + `Belfry Overlook` Shortcut Lever #0 back into `Upper Belfry Shaft`)
//! - Sunken Undercroft expedition (`Ash Cistern` → `Iron Guardroom` → `Cinder Stair`
//!   → `Furnace Antechamber` → `Sealed Vault` → `Soot Aqueduct` → `Bridge of Chains`)
//! - Pre-Boss Shortcut Loop (`Penitent Lift` Lever #1 opening straight up into `Cryo Sanctuary`!)
//! - `The First Kiln` (Boss: `THE KILN WARDEN` → unlocks directional triangular `FROST SPIKES`!)
//! - Post-boss sheer wall-cling ascent (`Cooling Flue` → `Rime Reliquary` → `High Spire Overlook`!).

use crate::items::ItemId;
use crate::rooms::{
    EnemyKind, EnemySpawn, Pedestal, PedestalKind, RoomKind, RoomTile, Urn, ROOM_H, ROOM_W,
};
use crate::types::{Bumper, GateLever, RimeBarrier, RuneTablet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorSide {
    Left,
    Right,
    Up,
    Down,
}

/// Heavy wrought-iron portcullis locking a doorway until `(gates_open & (1 << flag_id)) != 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomGate {
    pub side: DoorSide,
    pub flag_id: u8,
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
    pub gates: Vec<RoomGate>,
    pub levers: Vec<GateLever>,
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<EnemySpawn>,
    pub bumpers: Vec<Bumper>,
    pub barriers: Vec<RimeBarrier>,
    pub tablets: Vec<RuneTablet>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<Urn>,
    pub shrine: Option<(f32, f32)>,
    pub merchant: Option<(f32, f32)>,
    pub ashton: Option<(f32, f32)>,
    pub torches: Vec<(i32, i32)>,
    pub boss_id: Option<u8>,
    pub boss_name: &'static str,
}

fn fill_sz(
    tiles: &mut [RoomTile],
    rw: usize,
    rh: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    t: RoomTile,
) {
    for y in y0..=y1.min(rh - 1) {
        for x in x0..=x1.min(rw - 1) {
            tiles[y * rw + x] = t;
        }
    }
}

/// Add a clean 4-step single-jump staircase (`rows 12, 9, 6, 4`, `<= 48px` spacing) up to `door_u`.
fn add_standard_climb(tiles: &mut [RoomTile], rw: usize, rh: usize, ucol: usize) {
    fill_sz(tiles, rw, rh, 6, 12, 12, 12, RoomTile::Platform);
    fill_sz(tiles, rw, rh, 17, 12, 23, 12, RoomTile::Platform);
    fill_sz(tiles, rw, rh, 11, 9, 18, 9, RoomTile::Platform);
    fill_sz(tiles, rw, rh, 6, 6, 12, 6, RoomTile::Platform);
    fill_sz(tiles, rw, rh, 17, 6, 23, 6, RoomTile::Platform);
    fill_sz(tiles, rw, rh, ucol.saturating_sub(1), 4, (ucol + 4).min(rw - 3), 4, RoomTile::Platform);
}

fn carve_perimeter_and_doors(r: &mut WorldRoom) {
    let (rw, rh) = (r.w, r.h);
    for x in 0..rw {
        r.tiles[x] = RoomTile::Solid;
        r.tiles[rw + x] = RoomTile::Solid;
        r.tiles[(rh - 2) * rw + x] = RoomTile::Solid;
        r.tiles[(rh - 1) * rw + x] = RoomTile::Solid;
    }
    for y in 0..rh {
        r.tiles[y * rw] = RoomTile::Solid;
        r.tiles[y * rw + (rw - 1)] = RoomTile::Solid;
    }
    if r.door_l {
        for y in r.door_l_row..=(r.door_l_row + 3).min(rh - 3) {
            r.tiles[y * rw] = RoomTile::Air;
            r.tiles[y * rw + 1] = RoomTile::Air;
        }
    }
    if r.door_r {
        for y in r.door_r_row..=(r.door_r_row + 3).min(rh - 3) {
            r.tiles[y * rw + (rw - 1)] = RoomTile::Air;
            r.tiles[y * rw + (rw - 2)] = RoomTile::Air;
        }
    }
    if r.door_u {
        for x in r.door_u_col..=(r.door_u_col + 3).min(rw - 2) {
            for y in 0..=3 {
                r.tiles[y * rw + x] = RoomTile::Air;
            }
        }
    }
    if r.door_d {
        for x in r.door_d_col..=(r.door_d_col + 3).min(rw - 2) {
            r.tiles[(rh - 2) * rw + x] = RoomTile::Platform;
            r.tiles[(rh - 1) * rw + x] = RoomTile::Air;
        }
    }
}

fn blank_room(
    id: usize,
    name: &'static str,
    biome: u32,
    gx: i32,
    gy: i32,
    w: usize,
    h: usize,
    kind: RoomKind,
) -> WorldRoom {
    let std_row = h - 6; // 11 for h=17, 28 for h=34
    let mid_col = w / 2 - 2; // 13 for w=30, 22 for w=48
    WorldRoom {
        id,
        name,
        biome,
        gx,
        gy,
        w,
        h,
        kind,
        tiles: vec![RoomTile::Air; w * h],
        door_l: false,
        door_r: false,
        door_u: false,
        door_d: false,
        door_l_row: std_row,
        door_r_row: std_row,
        door_u_col: mid_col,
        door_d_col: mid_col,
        gates: Vec::new(),
        levers: Vec::new(),
        cleared: matches!(kind, RoomKind::Start | RoomKind::Shop | RoomKind::Treasure),
        visited: id == 0,
        spawns: Vec::new(),
        bumpers: Vec::new(),
        barriers: Vec::new(),
        tablets: Vec::new(),
        pedestals: Vec::new(),
        urns: Vec::new(),
        shrine: None,
        merchant: None,
        ashton: None,
        torches: Vec::new(),
        boss_id: None,
        boss_name: "",
    }
}

pub fn build_world() -> Vec<WorldRoom> {
    let mut rooms = vec![
        // 0..=3: Quiet snowy arrival -> soaring Belfry Shaft
        blank_room(0, "FROST CAUSEWAY", 1, -3, -1, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(1, "RUINED GATEHOUSE", 1, -2, -1, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(2, "SILENT NARTHEX", 2, -1, -1, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(3, "UPPER BELFRY SHAFT", 2, 0, -1, ROOM_W, 34, RoomKind::Combat),
        // 4..=11: Sanctuary, Lower Belfry, Merchant Nook & Upper Bell-Walk Loop
        blank_room(4, "CRYO SANCTUARY", 2, -1, 0, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(5, "NAVE GALLERY", 2, 1, 0, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(6, "CANDLE NOOK", 2, 3, 0, ROOM_W, ROOM_H, RoomKind::Shop),
        blank_room(7, "LOWER BELFRY SHAFT", 2, 0, 0, ROOM_W, 34, RoomKind::Combat),
        blank_room(8, "BROKEN CLERESTORY", 2, 2, 0, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(9, "BELL-ROPE CROSSING", 2, 2, -1, 48, ROOM_H, RoomKind::Combat),
        blank_room(10, "WEEPING CHAPEL", 2, 3, -1, ROOM_W, ROOM_H, RoomKind::Treasure),
        blank_room(11, "BELFRY OVERLOOK", 2, 1, -1, ROOM_W, ROOM_H, RoomKind::Combat),
        // 12..=19: Sunken Undercroft & Furnace Approach
        blank_room(12, "ASH CISTERN", 3, 0, 1, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(13, "IRON GUARDROOM", 3, 1, 1, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(14, "SOOT AQUEDUCT", 3, 0, 2, 48, ROOM_H, RoomKind::Combat),
        blank_room(15, "SEALED VAULT", 3, 1, 2, ROOM_W, ROOM_H, RoomKind::Treasure),
        blank_room(16, "CINDER STAIR", 3, 2, 1, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(17, "FURNACE ANTECHAMBER", 4, 2, 2, ROOM_W, ROOM_H, RoomKind::Combat),
        blank_room(18, "KILN THRESHOLD", 4, -1, 3, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(19, "BRIDGE OF CHAINS", 3, -1, 2, ROOM_W, ROOM_H, RoomKind::Start),
        // 20..=24: Boss 1, Sheer Cooling Flue Escape, Shortcut Lift & High Spire Vista!
        blank_room(20, "THE FIRST KILN", 4, -2, 3, ROOM_W, ROOM_H, RoomKind::Boss),
        blank_room(21, "COOLING FLUE", 3, -2, 2, ROOM_W, 34, RoomKind::Combat),
        blank_room(22, "RIME RELIQUARY", 3, -2, 1, ROOM_W, ROOM_H, RoomKind::Treasure),
        blank_room(23, "PENITENT LIFT", 2, -1, 1, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(24, "HIGH SPIRE OVERLOOK", 5, 0, -2, ROOM_W, ROOM_H, RoomKind::Treasure),
    ];

    // Custom mid-shaft balcony door row on Room 7 (`LOWER BELFRY SHAFT` <-> `4: CRYO SANCTUARY`)
    rooms[7].door_l_row = 15;

    // Explicit verified 25-room reciprocal edge list!
    const EDGES: &[(usize, DoorSide, usize)] = &[
        (0, DoorSide::Right, 1),
        (1, DoorSide::Right, 2),
        (2, DoorSide::Right, 3),
        (3, DoorSide::Right, 11), // Gated by flag_id: 0 (unlocked from 11)
        (3, DoorSide::Down, 7),
        (3, DoorSide::Up, 24),    // Sheer upper frost-spike flue!
        (4, DoorSide::Right, 7),
        (4, DoorSide::Down, 23),  // Gated by flag_id: 1 (unlocked from 23 before Boss!)
        (7, DoorSide::Right, 5),
        (5, DoorSide::Right, 8),
        (8, DoorSide::Right, 6),
        (8, DoorSide::Up, 9),
        (9, DoorSide::Right, 10),
        (11, DoorSide::Right, 9),
        (7, DoorSide::Down, 12),
        (12, DoorSide::Right, 13),
        (13, DoorSide::Right, 16),
        (16, DoorSide::Down, 17),
        (15, DoorSide::Right, 17),
        (14, DoorSide::Right, 15),
        (19, DoorSide::Right, 14),
        (23, DoorSide::Down, 19),
        (19, DoorSide::Down, 18),
        (20, DoorSide::Right, 18),
        (21, DoorSide::Down, 20), // Post-boss sheer ceiling escape!
        (22, DoorSide::Down, 21),
        (22, DoorSide::Right, 23),
    ];

    for &(a, side, b) in EDGES {
        match side {
            DoorSide::Right => {
                rooms[a].door_r = true;
                rooms[b].door_l = true;
            }
            DoorSide::Left => {
                rooms[a].door_l = true;
                rooms[b].door_r = true;
            }
            DoorSide::Down => {
                rooms[a].door_d = true;
                rooms[b].door_u = true;
            }
            DoorSide::Up => {
                rooms[a].door_u = true;
                rooms[b].door_d = true;
            }
        }
    }

    for r in &mut rooms {
        carve_perimeter_and_doors(r);
    }

    // =========================================================================
    // ROOM-BY-ROOM ARCHITECTURE, PROPS, ENEMIES & THIRD-PERSON CUBE DIALOGUE
    // =========================================================================

    // 0: FROST CAUSEWAY (-3,-1) — Silent snowy bridge. Zero enemies. Breath of cold air.
    {
        let r = &mut rooms[0];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 11, 12, 16, 12, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 19, 10, 24, 10, RoomTile::Platform);
        r.torches = vec![(112, 156), (368, 156)];
    }

    // 1: RUINED GATEHOUSE (-2,-1) — Crumbling outer arch + first Gothic Stele & Ash Coffers!
    {
        let r = &mut rooms[1];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 8, 11, 13, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 17, 11, 22, 11, RoomTile::Platform);
        r.tablets.push(RuneTablet {
            x: 152.0,
            y: 240.0,
            flag_bit: 0,
            inscription: "Beneath this Belfry burn the Three Kilns. Pilgrims, turn back from the ash.",
            cube_lines: vec![
                "Um... hot ash blowing everywhere? Definitely another prank by Ashton, uh, yeah?",
                "Ashton is like the coolest celebrity ever, so this must be a huge deal?",
                "The Cube is skating downstairs to find Ashton and turn the heater off, uh, yeah?",
            ],
        });
        r.urns = vec![
            Urn { x: 292.0, y: 240.0, broken: false },
            Urn { x: 316.0, y: 240.0, broken: false },
            Urn { x: 340.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(86, 148), (240, 140), (394, 148)];
    }

    // 2: SILENT NARTHEX (-1,-1) — Quiet cathedral vestibule teaching Tarnished Bell air-bounce!
    {
        let r = &mut rooms[2];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 6, 11, 11, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 18, 11, 23, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 11, 7, 18, 7, RoomTile::Platform);
        r.bumpers.push(Bumper { x: 240.0, y: 156.0, r: 12.0, hit_flash: 0 });
        r.urns = vec![
            Urn { x: 214.0, y: 112.0, broken: false },
            Urn { x: 266.0, y: 112.0, broken: false },
        ];
        r.torches = vec![(92, 146), (240, 128), (388, 146)];
    }

    // 3: UPPER BELFRY SHAFT (0,-1) — 30×34 soaring vertical crossroads!
    // Lower gallery is open (`L <-> 2`, `D <-> 7`, gated `R <-> 11`);
    // Upper flue (`rows 0..=18`) has SHEER smooth stone walls requiring `FROST SPIKES` to reach `24`!
    {
        let r = &mut rooms[3];
        r.cleared = true;
        // Sheer upper chimney walls framing `door_u` (`cols 13..=16`) — smooth stone for wall-cling!
        fill_sz(&mut r.tiles, ROOM_W, 34, 9, 2, 10, 18, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, 34, 19, 2, 20, 18, RoomTile::Solid);
        // Broken lower platforms stopping at row 24 (`y = 384`) — 354px below top exit!
        fill_sz(&mut r.tiles, ROOM_W, 34, 5, 29, 10, 29, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 19, 29, 24, 29, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 11, 26, 18, 26, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 7, 24, 11, 24, RoomTile::Platform);
        r.gates.push(RoomGate { side: DoorSide::Right, flag_id: 0 });
        r.tablets.push(RuneTablet {
            x: 112.0,
            y: 512.0,
            flag_bit: 1,
            inscription: "Only those clad in Rime-Thorns may scale the High Spire Flue.",
            cube_lines: vec![
                "Um... super smooth walls going straight up? Classic Ashton prank, uh, yeah?",
                "Probably greased them up with warm butter so The Cube slides right off?",
                "Good thing The Cube can just grab some pointy frost spikes first?",
            ],
        });
        r.torches = vec![(84, 430), (396, 430), (192, 280), (288, 280), (192, 120), (288, 120)];
    }

    // 4: CRYO SANCTUARY (-1,0) — Peaceful Save Font refuge + gated pre-boss floor hatch (`flag_id: 1`)!
    {
        let r = &mut rooms[4];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 8, 11, 13, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 17, 11, 22, 11, RoomTile::Platform);
        r.gates.push(RoomGate { side: DoorSide::Down, flag_id: 1 });
        r.shrine = Some((132.0, 240.0));
        r.ashton = Some((388.0, 240.0));
        r.tablets.push(RuneTablet {
            x: 316.0,
            y: 240.0,
            flag_bit: 2,
            inscription: "Drink of the Cryo Font, that thy frost endure the ash.",
            cube_lines: vec![
                "Ooh, freezing stone basin? Feels awesome on The Cube's corners, uh, yeah?",
                "And a floor grate locked from below? Bet Ashton hid the lever down there?",
            ],
        });
        r.torches = vec![(82, 144), (240, 134), (398, 144)];
    }

    // 7: LOWER BELFRY SHAFT (0,0) — 30×34 central hub connecting `U:3`, `L:4` (row 15 balcony), `R:5`, `D:12`!
    {
        let r = &mut rooms[7];
        // Solid stone Sanctuary Balcony on left (`cols 0..=9, row 19`) for `door_l_row = 15`!
        fill_sz(&mut r.tiles, ROOM_W, 34, 0, 19, 9, 20, RoomTile::Solid);
        // Full <=3-tile platform ladder from bottom (`row 32`) all the way up to `door_u` (`row 4`)!
        fill_sz(&mut r.tiles, ROOM_W, 34, 6, 29, 12, 29, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 18, 29, 24, 29, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 11, 26, 19, 26, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 5, 23, 12, 23, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 18, 23, 24, 23, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 11, 20, 19, 20, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 11, 16, 19, 16, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 5, 13, 12, 13, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 18, 13, 24, 13, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 11, 10, 19, 10, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 6, 7, 13, 7, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 17, 7, 23, 7, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 12, 4, 17, 4, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::AshHusk, x: 320.0, y: 512.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 248.0, y: 236.0, is_elite: false },
        ];
        r.bumpers = vec![
            Bumper { x: 240.0, y: 384.0, r: 11.0, hit_flash: 0 },
            Bumper { x: 240.0, y: 138.0, r: 11.0, hit_flash: 0 },
        ];
        r.torches = vec![(86, 444), (394, 444), (86, 248), (394, 248), (240, 96)];
    }

    // 5: NAVE GALLERY (1,0) — Gentle first combat hall with 2 slow Ash Husks (`1 dmg` Quick-Tap Tackle!).
    {
        let r = &mut rooms[5];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 7, 11, 13, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 17, 11, 23, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 12, 8, 17, 8, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::AshHusk, x: 210.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::AshHusk, x: 348.0, y: 240.0, is_elite: false },
        ];
        r.urns = vec![
            Urn { x: 228.0, y: 128.0, broken: false },
            Urn { x: 252.0, y: 128.0, broken: false },
        ];
        r.torches = vec![(92, 146), (240, 132), (388, 146)];
    }

    // 8: BROKEN CLERESTORY (2,0) — Junction east to `6: Candle Nook` and up to `9: Bell-Rope Crossing`!
    {
        let r = &mut rooms[8];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::AshHusk, x: 268.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 240.0, y: 122.0, is_elite: false },
        ];
        r.bumpers.push(Bumper { x: 152.0, y: 152.0, r: 11.0, hit_flash: 0 });
        r.torches = vec![(84, 148), (396, 148)];
    }

    // 6: CANDLE NOOK (3,0) — Cozy candle-lit Merchant Pilgrim alcove!
    {
        let r = &mut rooms[6];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 8, 10, 15, 10, RoomTile::Platform);
        r.merchant = Some((218.0, 240.0));
        r.pedestals = vec![
            Pedestal {
                x: 266.0,
                y: 240.0,
                kind: PedestalKind::SoulOrb,
                price: 10,
                taken: false,
                shop_bit: None,
            },
            Pedestal {
                x: 312.0,
                y: 240.0,
                kind: PedestalKind::Relic(ItemId::GildedFrost),
                price: 18,
                taken: false,
                shop_bit: Some(0),
            },
            Pedestal {
                x: 358.0,
                y: 240.0,
                kind: PedestalKind::Relic(ItemId::BellClapper),
                price: 24,
                taken: false,
                shop_bit: Some(1),
            },
            Pedestal {
                x: 404.0,
                y: 240.0,
                kind: PedestalKind::Relic(ItemId::GlacierCore),
                price: 32,
                taken: false,
                shop_bit: Some(2),
            },
        ];
        r.urns = vec![
            Urn { x: 118.0, y: 240.0, broken: false },
            Urn { x: 142.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(88, 146), (236, 132), (396, 146)];
    }

    // 9: BELL-ROPE CROSSING (2,-1) — Wide 48×17 suspended belfry catwalk with 3 Tarnished Bells!
    {
        let r = &mut rooms[9];
        let rw = 48;
        fill_sz(&mut r.tiles, rw, ROOM_H, 14, 14, 18, 14, RoomTile::Spike);
        fill_sz(&mut r.tiles, rw, ROOM_H, 29, 14, 33, 14, RoomTile::Spike);
        fill_sz(&mut r.tiles, rw, ROOM_H, 7, 11, 13, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 19, 11, 28, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 34, 11, 40, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 15, 7, 21, 7, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 27, 7, 33, 7, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 262.0, y: 142.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 502.0, y: 142.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::AshHusk, x: 376.0, y: 176.0, is_elite: false },
        ];
        r.bumpers = vec![
            Bumper { x: 256.0, y: 164.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 384.0, y: 118.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 504.0, y: 164.0, r: 12.0, hit_flash: 0 },
        ];
        r.torches = vec![(96, 142), (256, 128), (384, 128), (512, 128), (672, 142)];
    }

    // 10: WEEPING CHAPEL (3,-1) — Quiet side shrine rewarding exploration with a free VitalChalice!
    {
        let r = &mut rooms[10];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 10, 11, 19, 11, RoomTile::Platform);
        r.pedestals.push(Pedestal {
            x: 240.0,
            y: 176.0,
            kind: PedestalKind::Relic(ItemId::RimeHeart),
            price: 0,
            taken: false,
            shop_bit: None,
        });
        r.tablets.push(RuneTablet {
            x: 146.0,
            y: 240.0,
            flag_bit: 3,
            inscription: "Saint Vera sealed her heart in rime so the bells might rest.",
            cube_lines: vec![
                "Um... there is a glowing cold heart crystal on that ledge up there?",
                "Ashton probably forgot to lock it up when setting up the prank, uh, yeah?",
            ],
        });
        r.urns = vec![
            Urn { x: 332.0, y: 240.0, broken: false },
            Urn { x: 356.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(88, 144), (240, 120), (392, 144)];
    }

    // 11: BELFRY OVERLOOK (1,-1) — First Shield Acolyte duel + Shortcut Lever #0 back to Upper Belfry!
    {
        let r = &mut rooms[11];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 10, 10, 19, 10, RoomTile::Platform);
        r.gates.push(RoomGate { side: DoorSide::Left, flag_id: 0 });
        r.levers.push(GateLever { x: 96.0, y: 240.0, flag_id: 0 });
        r.ashton = Some((366.0, 240.0));
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::ShieldAcolyte, x: 256.0, y: 240.0, is_elite: false },
        ];
        r.bumpers.push(Bumper { x: 256.0, y: 118.0, r: 11.0, hit_flash: 0 });
        r.torches = vec![(92, 146), (240, 134), (388, 146)];
    }

    // 12: ASH CISTERN (0,1) — Entry into the Sunken Undercroft (`U <-> 7`, `R <-> 13`).
    {
        let r = &mut rooms[12];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::AshHusk, x: 168.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::AshHusk, x: 332.0, y: 240.0, is_elite: false },
        ];
        r.urns = vec![
            Urn { x: 96.0, y: 240.0, broken: false },
            Urn { x: 120.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(86, 148), (240, 136), (394, 148)];
    }

    // 13: IRON GUARDROOM (1,1) — Teaches flanking Shield Acolytes with overhead platforms & Bell!
    {
        let r = &mut rooms[13];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 8, 10, 13, 10, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 17, 10, 22, 10, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::ShieldAcolyte, x: 204.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::ShieldAcolyte, x: 336.0, y: 240.0, is_elite: false },
        ];
        r.bumpers.push(Bumper { x: 268.0, y: 112.0, r: 12.0, hit_flash: 0 });
        r.tablets.push(RuneTablet {
            x: 92.0,
            y: 240.0,
            flag_bit: 4,
            inscription: "The Iron Acolytes yield to no frontal blow. Strike from shadow or sky.",
            cube_lines: vec![
                "Um... big shields blocking The Cube from the front? Very Ashton energy?",
                "The Cube can hop over and slide right behind them though, uh, yeah?",
            ],
        });
        r.torches = vec![(84, 146), (240, 134), (396, 146)];
    }

    // 16: CINDER STAIR (2,1) — First heavy `KilnBrute` encounter descending toward the furnaces!
    {
        let r = &mut rooms[16];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 6, 11, 11, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 18, 11, 23, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 11, 7, 18, 7, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::KilnBrute, x: 284.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::AshHusk, x: 186.0, y: 176.0, is_elite: false },
        ];
        r.urns = vec![
            Urn { x: 224.0, y: 112.0, broken: false },
            Urn { x: 256.0, y: 112.0, broken: false },
        ];
        r.torches = vec![(88, 146), (240, 132), (392, 146)];
    }

    // 17: FURNACE ANTECHAMBER (2,2) — Glowing ember hall (`U <-> 16`, `L <-> 15`).
    {
        let r = &mut rooms[17];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::KilnBrute, x: 212.0, y: 240.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 312.0, y: 138.0, is_elite: false },
        ];
        r.bumpers.push(Bumper { x: 146.0, y: 142.0, r: 11.0, hit_flash: 0 });
        r.torches = vec![(86, 146), (240, 132), (394, 146)];
    }

    // 15: SEALED VAULT (1,2) — Open lower thoroughfare (`17 -> 15 -> 14`) + upper Rime-sealed Relic Vault!
    // Teases `FROST SPIKES` on first pass without any arcade text signs!
    {
        let r = &mut rooms[15];
        // Solid stone vault box on upper deck (`cols 10..=21, row 9` floor, `cols 20..=21, rows 2..=8` back wall)
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 10, 9, 21, 9, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 20, 2, 21, 8, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 4, 11, 9, 11, RoomTile::Platform);
        r.barriers.push(RimeBarrier {
            id: 0,
            x: 172.0,
            y: 144.0,
            w: 18.0,
            h: 112.0,
            broken: false,
            shake: 0,
        });
        r.pedestals.push(Pedestal {
            x: 256.0,
            y: 144.0,
            kind: PedestalKind::Relic(ItemId::QuicksilverGlaze),
            price: 0,
            taken: false,
            shop_bit: None,
        });
        r.urns = vec![
            Urn { x: 292.0, y: 144.0, broken: false },
            Urn { x: 380.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(84, 152), (256, 86), (396, 152)];
    }

    // 14: SOOT AQUEDUCT (0,2) — Wide 48×17 underground aqueduct gallery (`R <-> 15`, `L <-> 19`).
    {
        let r = &mut rooms[14];
        let rw = 48;
        fill_sz(&mut r.tiles, rw, ROOM_H, 16, 14, 19, 14, RoomTile::Spike);
        fill_sz(&mut r.tiles, rw, ROOM_H, 29, 14, 32, 14, RoomTile::Spike);
        fill_sz(&mut r.tiles, rw, ROOM_H, 8, 11, 15, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 21, 10, 27, 10, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 33, 11, 40, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, rw, ROOM_H, 16, 7, 31, 7, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::AshHusk, x: 186.0, y: 176.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::ShieldAcolyte, x: 384.0, y: 160.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 520.0, y: 132.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::AshHusk, x: 590.0, y: 240.0, is_elite: false },
        ];
        r.bumpers = vec![
            Bumper { x: 280.0, y: 146.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 492.0, y: 146.0, r: 12.0, hit_flash: 0 },
        ];
        r.torches = vec![(96, 146), (272, 132), (400, 132), (528, 132), (672, 146)];
    }

    // 19: BRIDGE OF CHAINS (-1,2) — Quiet atmospheric junction + hidden Mirror Shades alcove!
    {
        let r = &mut rooms[19];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.pedestals.push(Pedestal {
            x: 384.0,
            y: 96.0,
            kind: PedestalKind::Relic(ItemId::MirrorShades),
            price: 0,
            taken: false,
            shop_bit: None,
        });
        r.urns = vec![
            Urn { x: 96.0, y: 240.0, broken: false },
            Urn { x: 384.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(86, 146), (240, 128), (394, 146)];
    }

    // 23: PENITENT LIFT (-1,1) — Pre-Boss Shortcut Room!
    // Pull `GateLever { flag_id: 1 }` to permanently open the floor hatch directly into `4: Cryo Sanctuary`!
    {
        let r = &mut rooms[23];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.gates.push(RoomGate { side: DoorSide::Up, flag_id: 1 });
        r.levers.push(GateLever { x: 112.0, y: 96.0, flag_id: 1 });
        r.torches = vec![(84, 148), (240, 88), (396, 148)];
    }

    // 18: KILN THRESHOLD (-1,3) — Eerie silent corridor before `THE FIRST KILN` (`L <-> 20`, `U <-> 19`).
    {
        let r = &mut rooms[18];
        add_standard_climb(&mut r.tiles, ROOM_W, ROOM_H, r.door_u_col);
        r.tablets.push(RuneTablet {
            x: 168.0,
            y: 240.0,
            flag_bit: 5,
            inscription: "Beyond stands the First Warden, chained forever to stoke the ember.",
            cube_lines: vec![
                "Um... getting super toasty next door? The Cube's shades are fogging up?",
                "If Ashton rented a giant furnace knight for a prank, respect, uh, yeah?",
            ],
        });
        r.urns = vec![
            Urn { x: 344.0, y: 240.0, broken: false },
            Urn { x: 368.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(84, 146), (240, 134), (396, 146)];
    }

    // 20: THE FIRST KILN (-2,3) — Act 1 Boss Arena: `THE KILN WARDEN`!
    // Defeating the Warden unlocks directional triangular `FROST SPIKES` to climb `door_u` into `21`!
    {
        let r = &mut rooms[20];
        r.cleared = false;
        r.boss_id = Some(0);
        r.boss_name = "THE KILN WARDEN";
        r.gates.push(RoomGate { side: DoorSide::Up, flag_id: 2 });
        // Sheer upper chimney walls framing `door_u` (`cols 13..=16`) for post-boss Spike wall-cling!
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 10, 2, 11, 5, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 18, 2, 19, 5, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 4, 11, 8, 11, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 21, 11, 25, 11, RoomTile::Platform);
        r.spawns = vec![EnemySpawn {
            kind: EnemyKind::KilnWarden,
            x: 168.0,
            y: 240.0,
            is_elite: false,
        }];
        r.bumpers = vec![
            Bumper { x: 84.0, y: 96.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 396.0, y: 96.0, r: 12.0, hit_flash: 0 },
        ];
        r.torches = vec![(84, 146), (240, 132), (396, 146)];
    }

    // 21: COOLING FLUE (-2,2) — 30×34 sheer vertical chimney shaft!
    // Pure joyful post-boss `FROST SPIKES` wall-cling & Tarnished Bell climb (`D <-> 20`, `U <-> 22`)!
    {
        let r = &mut rooms[21];
        r.gates.push(RoomGate { side: DoorSide::Down, flag_id: 2 });
        fill_sz(&mut r.tiles, ROOM_W, 34, 8, 2, 9, 28, RoomTile::Solid);
        fill_sz(&mut r.tiles, ROOM_W, 34, 20, 2, 21, 28, RoomTile::Solid);
        // One mid-shaft breather ledge (`row 18`)
        fill_sz(&mut r.tiles, ROOM_W, 34, 12, 18, 17, 18, RoomTile::Platform);
        fill_sz(&mut r.tiles, ROOM_W, 34, 10, 30, 19, 30, RoomTile::Platform);
        r.spawns = vec![
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 240.0, y: 368.0, is_elite: false },
            EnemySpawn { kind: EnemyKind::CenserWisp, x: 240.0, y: 184.0, is_elite: false },
        ];
        r.bumpers = vec![
            Bumper { x: 240.0, y: 432.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 240.0, y: 240.0, r: 12.0, hit_flash: 0 },
            Bumper { x: 240.0, y: 112.0, r: 12.0, hit_flash: 0 },
        ];
        r.torches = vec![(176, 456), (304, 456), (176, 280), (304, 280), (176, 120), (304, 120)];
    }

    // 22: RIME RELIQUARY (-2,1) — Reward vault at top of `Cooling Flue`!
    // Claim `IronBuckler` (+2 Shields) & smash `RimeBarrier { id: 1 }` to burst back into `23`!
    {
        let r = &mut rooms[22];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 8, 11, 16, 11, RoomTile::Platform);
        r.barriers.push(RimeBarrier {
            id: 1,
            x: 388.0,
            y: 240.0,
            w: 18.0,
            h: 208.0, // Full floor-to-ceiling seal — zero jumping over!
            broken: false,
            shake: 0,
        });
        r.pedestals.push(Pedestal {
            x: 156.0,
            y: 176.0,
            kind: PedestalKind::Relic(ItemId::IroncladRime),
            price: 0,
            taken: false,
            shop_bit: None,
        });
        r.urns = vec![
            Urn { x: 286.0, y: 240.0, broken: false },
            Urn { x: 310.0, y: 240.0, broken: false },
        ];
        r.torches = vec![(88, 146), (240, 132), (392, 146)];
    }

    // 24: HIGH SPIRE OVERLOOK (0,-2) — Act 1 Finale Vista overlooking the starry Clockwork Keep!
    {
        let r = &mut rooms[24];
        fill_sz(&mut r.tiles, ROOM_W, ROOM_H, 10, 11, 19, 11, RoomTile::Platform);
        r.pedestals.push(Pedestal {
            x: 240.0,
            y: 176.0,
            kind: PedestalKind::Relic(ItemId::SpireKeystone),
            price: 0,
            taken: false,
            shop_bit: None,
        });
        r.tablets.push(RuneTablet {
            x: 142.0,
            y: 240.0,
            flag_bit: 6,
            inscription: "Ahead rises the Clockwork Keep, where the Second Kiln slumbers.",
            cube_lines: vec![
                "Um... giant castle in the clouds? Ashton's budget is unreal, uh, yeah?",
                "At least it is freezing up here! The Cube wins round one, uh, yeah?",
            ],
        });
        r.torches = vec![(86, 152), (394, 152)];
    }

    rooms
}
