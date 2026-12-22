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

impl DoorSide {
    pub fn opposite(self) -> Self {
        match self {
            DoorSide::Left => DoorSide::Right,
            DoorSide::Right => DoorSide::Left,
            DoorSide::Up => DoorSide::Down,
            DoorSide::Down => DoorSide::Up,
        }
    }

    pub fn dir(self) -> (i32, i32) {
        match self {
            DoorSide::Left => (-1, 0),
            DoorSide::Right => (1, 0),
            DoorSide::Up => (0, -1),
            DoorSide::Down => (0, 1),
        }
    }
}

/// Explicit room-to-room doorway link supporting multiple exits per wall and
/// arbitrary multi-cell room footprints without relying on `(gx, gy)` lookup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorLink {
    pub side: DoorSide,
    /// Starting tile row for Left/Right doors (spans `pos..pos+5`),
    /// or starting tile column for Up/Down doors (spans `pos..pos+4`).
    pub pos: usize,
    pub target_room: usize,
    pub spawn_x: f32,
    pub spawn_y: f32,
    /// Optional gate flag: door stays sealed while `(gates_open & (1 << flag_id)) == 0`.
    pub gate_flag: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct WorldRoom {
    pub id: usize,
    pub name: &'static str,
    pub biome: u32,
    pub gx: i32,
    pub gy: i32,
    /// Pixel position in LDtk's `"worldLayout": "Free"` canvas (single source of truth for map layout).
    pub world_x: i32,
    pub world_y: i32,
    pub w: usize,
    pub h: usize,
    pub kind: RoomKind,
    pub tiles: Vec<RoomTile>,
    pub doors: Vec<DoorLink>,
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

impl WorldRoom {
    pub fn default_door_pos(&self, side: DoorSide) -> usize {
        match side {
            DoorSide::Left | DoorSide::Right => self.h - 6, // 11 for h=17, 28 for h=34
            DoorSide::Up | DoorSide::Down => self.w / 2 - 2, // 13 for w=30, 22 for w=48
        }
    }

    pub fn entry_spawn(&self, side: DoorSide, pos: usize) -> (f32, f32) {
        match side {
            DoorSide::Left => (32.0, (pos + 4) as f32 * 16.0),
            DoorSide::Right => ((self.w as f32 * 16.0) - 32.0, (pos + 4) as f32 * 16.0),
            DoorSide::Up => ((pos + 2) as f32 * 16.0, 46.0),
            DoorSide::Down => ((pos + 2) as f32 * 16.0, (self.h - 2) as f32 * 16.0 - 12.0),
        }
    }

    pub fn has_door(&self, side: DoorSide) -> bool {
        self.doors.iter().any(|d| d.side == side)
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
    WorldRoom {
        id,
        name,
        biome,
        gx,
        gy,
        world_x: gx * 512,
        world_y: gy * 304,
        w,
        h,
        kind,
        tiles: vec![RoomTile::Air; w * h],
        doors: Vec::new(),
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

fn link_rooms(
    rooms: &mut [WorldRoom],
    a: usize,
    side_a: DoorSide,
    pos_a: Option<usize>,
    b: usize,
    pos_b: Option<usize>,
    gate_flag: Option<u8>,
) {
    let side_b = side_a.opposite();
    let pa = pos_a.unwrap_or_else(|| rooms[a].default_door_pos(side_a));
    let pb = pos_b.unwrap_or_else(|| rooms[b].default_door_pos(side_b));
    let (ax, ay) = rooms[a].entry_spawn(side_a, pa);
    let (bx, by) = rooms[b].entry_spawn(side_b, pb);
    rooms[a].doors.push(DoorLink {
        side: side_a,
        pos: pa,
        target_room: b,
        spawn_x: bx,
        spawn_y: by,
        gate_flag,
    });
    rooms[b].doors.push(DoorLink {
        side: side_b,
        pos: pb,
        target_room: a,
        spawn_x: ax,
        spawn_y: ay,
        gate_flag,
    });
}

pub fn build_world() -> Vec<WorldRoom> {
    let mut rooms = vec![
        // 0..=3: Quiet snowy arrival -> soaring Belfry Shaft
        blank_room(0, "FROST CAUSEWAY", 1, -3, -1, 60, ROOM_H, RoomKind::Start),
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

    // Explicit verified 25-room reciprocal DoorLink table:
    // (room_a, side_a, custom_pos_a, room_b, custom_pos_b, optional_gate_flag)
    const EDGES: &[(usize, DoorSide, Option<usize>, usize, Option<usize>, Option<u8>)] = &[
        (0, DoorSide::Right, None, 1, None, None),
        (1, DoorSide::Right, None, 2, None, None),
        (2, DoorSide::Right, None, 3, None, None),
        (3, DoorSide::Right, None, 11, None, Some(0)), // Gated by flag_id: 0 (unlocked from 11)
        (3, DoorSide::Down, None, 7, None, None),
        (3, DoorSide::Up, None, 24, None, None), // Sheer upper frost-spike flue!
        (4, DoorSide::Right, None, 7, Some(15), None), // Mid-shaft balcony door on Room 7!
        (4, DoorSide::Down, None, 23, None, Some(1)), // Gated by flag_id: 1 (unlocked from 23 before Boss!)
        (7, DoorSide::Right, None, 5, None, None),
        (5, DoorSide::Right, None, 8, None, None),
        (8, DoorSide::Right, None, 6, None, None),
        (8, DoorSide::Up, None, 9, None, None),
        (9, DoorSide::Right, None, 10, None, None),
        (11, DoorSide::Right, None, 9, None, None),
        (7, DoorSide::Down, None, 12, None, None),
        (12, DoorSide::Right, None, 13, None, None),
        (13, DoorSide::Right, None, 16, None, None),
        (16, DoorSide::Down, None, 17, None, None),
        (15, DoorSide::Right, None, 17, None, None),
        (14, DoorSide::Right, None, 15, None, None),
        (19, DoorSide::Right, None, 14, None, None),
        (23, DoorSide::Down, None, 19, None, None),
        (19, DoorSide::Down, None, 18, None, None),
        (20, DoorSide::Right, None, 18, None, None),
        (21, DoorSide::Down, None, 20, None, Some(2)), // Post-boss sheer ceiling escape!
        (22, DoorSide::Down, None, 21, None, None),
        (22, DoorSide::Right, None, 23, None, None),
    ];

    for &(a, side_a, pos_a, b, pos_b, gate_flag) in EDGES {
        link_rooms(&mut rooms, a, side_a, pos_a, b, pos_b, gate_flag);
    }

    // Room-specific metadata: pedestals, stele dialogue & boss info.
    rooms[0].tablets.push(RuneTablet {
        x: 780.0,
        y: 240.0,
        flag_bit: 7,
        inscription: "Pilgrim, turn back. Hot ash drifts up from the First Kiln.",
        cube_lines: vec![
            "Hot ash melting all the good snow. Wait—are the cameras rolling?",
            "A whole ruined cathedral for the Prank'd revival? Ashton went all out.",
            "The Cube is skating right into this. Season 9 is gonna be huge.",
        ],
    });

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
