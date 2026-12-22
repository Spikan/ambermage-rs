//! Act I world metadata for **THE ASHEN BELFRY** (focused 10-room multi-screen layout).
//! All room tiles & entity placements (enemies, bells, urns, levers, barriers, shrines, Ashton,
//! torches) are loaded directly from **`levels/act1.ldtk`** — the single source of truth!
//!
//! Desktop builds also support live **F5** hot-reload from `levels/act1.ldtk` on disk.

use crate::items::ItemId;
use crate::ldtk::apply_ldtk_overrides;
use crate::rooms::{Pedestal, PedestalKind, RoomKind, RoomTile, ROOM_H, ROOM_W};
use crate::types::RuneTablet;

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
    /// Stable identifier (independent of vector index) for dialogue, saves, and triggers.
    pub key: &'static str,
    pub name: &'static str,
    pub biome: u32,
    /// Pixel position in LDtk's `"worldLayout": "Free"` canvas (single source of truth for map layout).
    pub world_x: i32,
    pub world_y: i32,
    pub w: usize,
    pub h: usize,
    pub kind: RoomKind,
    pub tiles: Vec<RoomTile>,
    pub doors: Vec<DoorLink>,
    pub levers: Vec<crate::types::GateLever>,
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<crate::rooms::EnemySpawn>,
    pub bumpers: Vec<crate::types::Bumper>,
    pub barriers: Vec<crate::types::RimeBarrier>,
    pub tablets: Vec<RuneTablet>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<crate::rooms::Urn>,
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
            DoorSide::Left | DoorSide::Right => self.h - 6,
            DoorSide::Up | DoorSide::Down => self.w / 2 - 2,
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
    key: &'static str,
    name: &'static str,
    biome: u32,
    tx: i32,
    ty: i32,
    w: usize,
    h: usize,
    kind: RoomKind,
) -> WorldRoom {
    WorldRoom {
        id,
        key,
        name,
        biome,
        world_x: tx * 16,
        world_y: ty * 16,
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
    pos_a: usize,
    b: usize,
    pos_b: usize,
    gate_flag: Option<u8>,
) {
    let side_b = side_a.opposite();
    let (ax, ay) = rooms[a].entry_spawn(side_a, pos_a);
    let (bx, by) = rooms[b].entry_spawn(side_b, pos_b);
    rooms[a].doors.push(DoorLink {
        side: side_a,
        pos: pos_a,
        target_room: b,
        spawn_x: bx,
        spawn_y: by,
        gate_flag,
    });
    rooms[b].doors.push(DoorLink {
        side: side_b,
        pos: pos_b,
        target_room: a,
        spawn_x: ax,
        spawn_y: ay,
        gate_flag,
    });
}

pub fn build_world() -> Vec<WorldRoom> {
    let mut rooms = vec![
        blank_room(0, "frost_causeway", "FROST CAUSEWAY", 1, -60, 26, 60, ROOM_H, RoomKind::Start),
        blank_room(1, "silent_narthex", "SILENT NARTHEX", 2, 2, 19, 48, 24, RoomKind::Combat),
        blank_room(2, "belfry_shaft", "BELFRY SHAFT", 2, 52, 19, ROOM_W, 54, RoomKind::Combat),
        blank_room(3, "cryo_sanctuary", "CRYO SANCTUARY", 2, 20, 56, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(4, "bell_rope_nave", "BELL-ROPE NAVE", 2, 84, 19, 64, 24, RoomKind::Combat),
        blank_room(5, "soot_cistern", "SOOT CISTERN", 3, 84, 45, 64, 28, RoomKind::Combat),
        blank_room(6, "kiln_threshold", "KILN THRESHOLD", 4, 84, 75, ROOM_W, ROOM_H, RoomKind::Start),
        blank_room(7, "first_kiln", "THE FIRST KILN", 4, 20, 75, 62, 22, RoomKind::Boss),
        blank_room(8, "cooling_flue", "COOLING FLUE", 3, -12, 56, ROOM_W, 41, RoomKind::Combat),
        blank_room(9, "high_spire_overlook", "HIGH SPIRE OVERLOOK", 5, 43, 0, 48, ROOM_H, RoomKind::Treasure),
    ];

    // All 11 DoorLinks are strictly orthogonal with an EXACT 32px (2-tile) gap!
    const EDGES: &[(usize, DoorSide, usize, usize, usize, Option<u8>)] = &[
        (0, DoorSide::Right, 11, 1, 18, None),
        (1, DoorSide::Right, 18, 2, 18, None),
        (2, DoorSide::Up, 13, 9, 22, None),        // Sheer upper Frost Spikes flue!
        (2, DoorSide::Right, 18, 4, 18, Some(0)),  // Shortcut gate 0 (unlocked by lever in R4!)
        (2, DoorSide::Right, 48, 5, 22, None),
        (2, DoorSide::Left, 48, 3, 11, None),      // Lower-left glowing Cryo Font entrance!
        (4, DoorSide::Down, 54, 5, 54, None),
        (5, DoorSide::Down, 13, 6, 13, None),
        (6, DoorSide::Left, 11, 7, 11, None),
        (7, DoorSide::Left, 16, 8, 35, Some(1)),   // Boss gate 1 (opens when Kiln Warden falls!)
        (8, DoorSide::Right, 11, 3, 11, Some(1)),  // Sealed until Kiln Warden falls so players can't soft-lock early!
    ];

    for &(a, side_a, pos_a, b, pos_b, gate_flag) in EDGES {
        link_rooms(&mut rooms, a, side_a, pos_a, b, pos_b, gate_flag);
    }

    // Declarative room metadata keyed by stable `WorldRoom::key` (no brittle numeric indices!).
    const TABLET_DEFS: &[(&str, f32, f32, u8, &str, &[&str])] = &[
        (
            "frost_causeway",
            780.0,
            240.0,
            0,
            "Pilgrim, turn back. Hot ash drifts up from the First Kiln.",
            &[
                "Enemy picture of a hot ash inbound? Um, yeah, that's melting all the good snow.",
                "Whoa, a whole ruined church for Prank'd? Ashton must have sold his boat, uh yeah.",
                "Okay Ashton, come on out! The Cube knows you're hiding behind a bush, yeah?",
            ],
        ),
        (
            "belfry_shaft",
            112.0,
            832.0,
            1,
            "Only those clad in rime-thorns may scale the High Spire Flue.",
            &[
                "Super smooth walls going straight up? The Cube slid right back down, uh yeah.",
                "Needs pointy ice spikes to climb that. Like a tactical ladder, yeah?",
                "Um, something cold is glowing behind that left door. Good vibes, yeah.",
            ],
        ),
        (
            "cryo_sanctuary",
            248.0,
            240.0,
            2,
            "Drink of the Cryo Font, that thy frost endure the ash.",
            &[
                "Enemy birdbath secured. Um, feels awesome on The Cube's corners, uh yeah.",
                "Wait, if this is the green room, where are the little triangle sandwiches?",
            ],
        ),
        (
            "kiln_threshold",
            168.0,
            240.0,
            3,
            "Beyond stands the First Warden. Slide cleanly through his embers to hurl them back.",
            &[
                "Warning: hostile really big toaster inbound? Shades are getting all foggy, yeah.",
                "Um, Ashton, come out before The Cube gets toasted! Pretty big prank, uh yeah.",
            ],
        ),
        (
            "high_spire_overlook",
            240.0,
            240.0,
            4,
            "Ahead rises the Clockwork Keep, where the Second Kiln slumbers.",
            &[
                "Big castle in the clouds! The Cube bets there is a giant trophy up there. Or a dog?",
                "Episode 1 complete! Okay Ashton, come on out with the cameras, uh yeah!",
            ],
        ),
    ];

    const PEDESTAL_DEFS: &[(&str, f32, f32, ItemId)] = &[
        ("bell_rope_nave", 800.0, 192.0, ItemId::QuicksilverGlaze),
        ("cooling_flue", 424.0, 352.0, ItemId::RimeHeart),
        ("high_spire_overlook", 560.0, 240.0, ItemId::SpireKeystone),
    ];

    const BOSS_DEFS: &[(&str, u8, &str)] = &[("first_kiln", 0, "THE KILN WARDEN")];

    for &(rkey, x, y, flag_bit, inscription, lines) in TABLET_DEFS {
        if let Some(r) = rooms.iter_mut().find(|r| r.key == rkey) {
            r.tablets.push(RuneTablet {
                x,
                y,
                flag_bit,
                inscription,
                cube_lines: lines.to_vec(),
            });
        }
    }
    for &(rkey, x, y, item) in PEDESTAL_DEFS {
        if let Some(r) = rooms.iter_mut().find(|r| r.key == rkey) {
            r.pedestals.push(Pedestal {
                x,
                y,
                kind: PedestalKind::Relic(item),
                price: 0,
                taken: false,
                shop_bit: None,
            });
        }
    }
    for &(rkey, boss_id, boss_name) in BOSS_DEFS {
        if let Some(r) = rooms.iter_mut().find(|r| r.key == rkey) {
            r.cleared = false;
            r.boss_id = Some(boss_id);
            r.boss_name = boss_name;
        }
    }

    apply_ldtk_overrides(&mut rooms, ACT1_LDTK)
        .expect("embedded levels/act1.ldtk must be valid LDtk 1.5.3 JSON");

    rooms
}
