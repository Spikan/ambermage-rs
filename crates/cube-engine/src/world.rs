//! Act I world metadata for **THE ASHEN BELFRY**.
//! All room tiles & entity placements (enemies, bells, urns, levers, barriers, shrines, Ashton,
//! merchant, torches) are loaded directly from **`levels/act1.ldtk`** — the single source of truth!
//!
//! Desktop builds also support live **F5** hot-reload from `levels/act1.ldtk` on disk.

use crate::items::ItemId;
use crate::ldtk::apply_ldtk_overrides;
use crate::rooms::{EnemySpawn, Pedestal, PedestalKind, RoomKind, RoomTile, Urn, ROOM_H, ROOM_W};
use crate::types::{Bumper, GateLever, RimeBarrier, RuneTablet};

/// Embedded single source of truth for Act I tiles & entities (shared by desktop, web & tests!).
pub const ACT1_LDTK: &str = include_str!("../../../levels/act1.ldtk");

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
        blank_room(17, "FURNACE ANTECHAMBER", 3, 2, 2, ROOM_W, ROOM_H, RoomKind::Combat),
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
        (3, DoorSide::Up, 24), // Sheer upper frost-spike flue!
        (4, DoorSide::Right, 7),
        (4, DoorSide::Down, 23), // Gated by flag_id: 1 (unlocked from 23 before Boss!)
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

    // Room-specific metadata: gates, pedestals, stele dialogue & boss info.
    rooms[1].tablets.push(RuneTablet {
        x: 152.0,
        y: 240.0,
        flag_bit: 0,
        inscription: "Beneath this belfry burn the Three Kilns. Pilgrims, turn back from the ash.",
        cube_lines: vec![
            "Hot ash blowing up here and melting all the good snow. Definitely Ashton.",
            "The Cube doesn't even want to be a puddle today.",
            "Time to skate downstairs and shut the heater off, uh, yeah?",
        ],
    });

    rooms[3].cleared = true;
    rooms[3].gates.push(RoomGate { side: DoorSide::Right, flag_id: 0 });
    rooms[3].tablets.push(RuneTablet {
        x: 112.0,
        y: 512.0,
        flag_bit: 1,
        inscription: "Only those clad in rime-thorns may scale the High Spire Flue.",
        cube_lines: vec![
            "Super smooth walls going straight up. Classic Ashton move.",
            "He probably greased them so The Cube slides right back down.",
            "The Cube is gonna need some frost spikes first.",
        ],
    });

    rooms[4].gates.push(RoomGate { side: DoorSide::Down, flag_id: 1 });
    rooms[4].tablets.push(RuneTablet {
        x: 316.0,
        y: 240.0,
        flag_bit: 2,
        inscription: "Drink of the Cryo Font, that thy frost endure the ash.",
        cube_lines: vec![
            "Freezing stone basin. Great for The Cube's corners.",
            "Floor grate's locked from underneath, though. Ashton definitely hid the lever.",
        ],
    });

    rooms[6].pedestals = vec![
        Pedestal { x: 266.0, y: 240.0, kind: PedestalKind::SoulOrb, price: 10, taken: false, shop_bit: None },
        Pedestal { x: 312.0, y: 240.0, kind: PedestalKind::Relic(ItemId::GildedFrost), price: 18, taken: false, shop_bit: Some(0) },
        Pedestal { x: 358.0, y: 240.0, kind: PedestalKind::Relic(ItemId::BellClapper), price: 24, taken: false, shop_bit: Some(1) },
        Pedestal { x: 404.0, y: 240.0, kind: PedestalKind::Relic(ItemId::GlacierCore), price: 32, taken: false, shop_bit: Some(2) },
    ];

    rooms[10].pedestals.push(Pedestal {
        x: 240.0,
        y: 176.0,
        kind: PedestalKind::Relic(ItemId::RimeHeart),
        price: 0,
        taken: false,
        shop_bit: None,
    });
    rooms[10].tablets.push(RuneTablet {
        x: 146.0,
        y: 240.0,
        flag_bit: 3,
        inscription: "Saint Vera sealed her heart in rime so the bells might rest.",
        cube_lines: vec![
            "There's a glowing cold heart up on that ledge.",
            "Ashton must've left it out by accident during setup.",
        ],
    });

    rooms[11].gates.push(RoomGate { side: DoorSide::Left, flag_id: 0 });

    rooms[13].tablets.push(RuneTablet {
        x: 92.0,
        y: 240.0,
        flag_bit: 4,
        inscription: "The Iron Acolytes yield to no frontal blow. Strike from shadow or sky.",
        cube_lines: vec![
            "Enemy shield guy inbound. Blocking from the front is pretty cheap.",
            "Just hop over and slide straight into his back.",
        ],
    });

    rooms[15].pedestals.push(Pedestal {
        x: 256.0,
        y: 144.0,
        kind: PedestalKind::Relic(ItemId::QuicksilverGlaze),
        price: 0,
        taken: false,
        shop_bit: None,
    });

    rooms[19].pedestals.push(Pedestal {
        x: 384.0,
        y: 96.0,
        kind: PedestalKind::Relic(ItemId::MirrorShades),
        price: 0,
        taken: false,
        shop_bit: None,
    });

    rooms[23].gates.push(RoomGate { side: DoorSide::Up, flag_id: 1 });

    rooms[18].tablets.push(RuneTablet {
        x: 168.0,
        y: 240.0,
        flag_bit: 5,
        inscription: "Beyond stands the First Warden. Slide cleanly through his embers to hurl them back.",
        cube_lines: vec![
            "Getting real toasty next door. Shades are fogging up.",
            "Good thing there's a Cryo Font right here. If Ashton rented a furnace knight, respect, uh, yeah?",
        ],
    });

    rooms[20].cleared = false;
    rooms[20].boss_id = Some(0);
    rooms[20].boss_name = "THE KILN WARDEN";
    rooms[20].gates.push(RoomGate { side: DoorSide::Up, flag_id: 2 });

    rooms[21].gates.push(RoomGate { side: DoorSide::Down, flag_id: 2 });

    rooms[22].pedestals.push(Pedestal {
        x: 156.0,
        y: 176.0,
        kind: PedestalKind::Relic(ItemId::IroncladRime),
        price: 0,
        taken: false,
        shop_bit: None,
    });

    rooms[24].pedestals.push(Pedestal {
        x: 240.0,
        y: 176.0,
        kind: PedestalKind::Relic(ItemId::SpireKeystone),
        price: 0,
        taken: false,
        shop_bit: None,
    });
    rooms[24].tablets.push(RuneTablet {
        x: 142.0,
        y: 240.0,
        flag_bit: 6,
        inscription: "Ahead rises the Clockwork Keep, where the Second Kiln slumbers.",
        cube_lines: vec![
            "Huge castle out there in the clouds. Ashton's budget is unreal.",
            "At least the wind is freezing up here. Round one goes to The Cube.",
        ],
    });

    // Load ALL room tiles & entity placements directly from `levels/act1.ldtk`!
    apply_ldtk_overrides(&mut rooms, ACT1_LDTK)
        .expect("embedded levels/act1.ldtk must be valid LDtk 1.5.3 JSON");

    rooms
}
