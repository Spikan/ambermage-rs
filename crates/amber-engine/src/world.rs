//! Handcrafted 22-room sequential Metroidvania progression map across 5 biomes:
//!
//!   [CITADEL GATE (0,0)] ──► [EAST CLOISTER] ──► [CITADEL KEEP: Boss 1 Iron Sentinel]
//!     │  ▲                      (60x17)             └─ drops FROST PRISM!
//!     │  │                                          └─► [RELIC ALCOVE]: WIND BOOTS (Double Jump!)
//!     │  │                                                └─ [SOLAR shortcut] (back from Cinder!)
//!     │  └─ [FROST GATE] ──► [Sunken Crypt: Boss 2 Tide Archon]
//!     │                         └─ drops CHAIN SPARK + Crypt Seal (1/3)!
//!     │                         └─► [TIDAL LOCK] ─[SPARK GATE]─► [Clockwork Vault: Boss 3 Clockwork Sentinel]
//!     │                                                            └─ drops SUNFIRE CORE + Clockwork Seal (2/3)!
//!     │                                                            └─► [FURNACE BRIDGE] ─[SOLAR GATE]─► [Cinder Sanctum: Boss 4 Cinder Archon]
//!     │                                                                                                   └─ drops PRISM SPLIT + Cinder Seal (3/3)!
//!     ├─ [SOLAR GATE] ──► [CITADEL CELLAR] (secret: Bramble Ring + Vital Chalice!)
//!     └─ [GRAND NAVE] ─[3 SEALS]─► [SPIRE ASCENT] ──► [SOLAR SANCTUM: Final Boss Solar Sovereign!]

use crate::items::ItemId;
use crate::rooms::{
    EnemyKind, EnemySpawn, Pedestal, PedestalKind, RoomKind, RoomTile, Urn, ROOM_H, ROOM_W,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateKind {
    Frost,
    Spark,
    Solar,
    ThreeSeals,
}

impl GateKind {
    pub fn label(self) -> &'static str {
        match self {
            GateKind::Frost => "FROST",
            GateKind::Spark => "SPARK",
            GateKind::Solar => "SOLAR",
            GateKind::ThreeSeals => "3 SEALS",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            GateKind::Frost => 0x6CE4FF,
            GateKind::Spark => 0xFFD23F,
            GateKind::Solar => 0xFF6B2B,
            GateKind::ThreeSeals => 0xFFF2A6,
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            GateKind::Frost => "HIT WITH FROST",
            GateKind::Spark => "HIT WITH SPARK",
            GateKind::Solar => "CHARGE SUNFIRE",
            GateKind::ThreeSeals => "NEED 3 SEALS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorSide {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomGate {
    pub side: DoorSide,
    pub kind: GateKind,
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
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<EnemySpawn>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<Urn>,
    pub shrine: Option<(f32, f32)>,
    pub merchant: Option<(f32, f32)>,
    pub gates: Vec<RoomGate>,
    pub torches: Vec<(i32, i32)>,
    /// Unique persistent boss bit `0..=4` (`4` = Final Boss Solar Sovereign victory!).
    pub boss_id: Option<u8>,
    /// Optional Seal bit `0=Crypt`, `1=Clockwork`, `2=Cinder` lit on defeating this boss.
    pub seal_bit: Option<u8>,
    /// Weapon / movement boon granted directly upon defeating this boss!
    pub boss_boon: Option<ItemId>,
    pub boss_name: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorldSpec {
    name: &'static str,
    gx: i32,
    gy: i32,
    biome: u32,
    kind: RoomKind,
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

fn fill(tiles: &mut [RoomTile], x0: usize, y0: usize, x1: usize, y1: usize, t: RoomTile) {
    fill_sz(tiles, ROOM_W, ROOM_H, x0, y0, x1, y1, t);
}

#[allow(clippy::too_many_arguments)]
fn base_box_sz(
    rw: usize,
    rh: usize,
    door_l: bool,
    door_r: bool,
    door_u: bool,
    door_d: bool,
    l_row: usize,
    r_row: usize,
    u_col: usize,
    d_col: usize,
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
    carve_doors_sz(&mut tiles, rw, rh, door_l, door_r, door_u, door_d, l_row, r_row, u_col, d_col);
    tiles
}

#[allow(clippy::too_many_arguments)]
fn carve_doors_sz(
    tiles: &mut [RoomTile],
    rw: usize,
    rh: usize,
    door_l: bool,
    door_r: bool,
    door_u: bool,
    door_d: bool,
    l_row: usize,
    r_row: usize,
    u_col: usize,
    d_col: usize,
) {
    if door_l {
        for y in l_row..=(l_row + 3).min(rh - 3) {
            tiles[y * rw] = RoomTile::Air;
            tiles[y * rw + 1] = RoomTile::Air;
        }
    }
    if door_r {
        for y in r_row..=(r_row + 3).min(rh - 3) {
            tiles[y * rw + (rw - 1)] = RoomTile::Air;
            tiles[y * rw + (rw - 2)] = RoomTile::Air;
        }
    }
    if door_u {
        for x in u_col..=(u_col + 3).min(rw - 2) {
            tiles[x] = RoomTile::Air;
            tiles[rw + x] = RoomTile::Air;
            tiles[2 * rw + x] = RoomTile::Air;
            tiles[3 * rw + x] = RoomTile::Air;
        }
        // Comfortable 3-tile (48px) step spacing so NO upward door can ever softlock a single-jump player!
        fill_sz(tiles, rw, rh, u_col.saturating_sub(2), 4, u_col + 5, 4, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col.saturating_sub(3), 7, u_col + 6, 7, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col.saturating_sub(2), 10, u_col + 5, 10, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col.saturating_sub(4), 12, u_col + 1, 12, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col + 2, 12, u_col + 7, 12, RoomTile::Platform);
    }
    if door_d {
        for x in d_col..=(d_col + 3).min(rw - 2) {
            tiles[(rh - 5) * rw + x] = RoomTile::Air;
            tiles[(rh - 4) * rw + x] = RoomTile::Air;
            tiles[(rh - 3) * rw + x] = RoomTile::Air;
            tiles[(rh - 2) * rw + x] = RoomTile::Platform;
            tiles[(rh - 1) * rw + x] = RoomTile::Air;
        }
    }
}

pub fn build_world() -> Vec<WorldRoom> {
    let specs: [WorldSpec; 22] = [
        // 1. DUSK CITADEL (Opening + Hub showing Frost, Solar & 3-Seal gates!)
        WorldSpec { name: "CITADEL GATE", gx: 0, gy: 0, biome: 1, kind: RoomKind::Start },
        WorldSpec { name: "GRAND NAVE", gx: 0, gy: -1, biome: 1, kind: RoomKind::Start },
        WorldSpec { name: "CITADEL CELLAR", gx: 0, gy: 1, biome: 1, kind: RoomKind::Treasure },
        WorldSpec { name: "EAST CLOISTER", gx: 1, gy: 0, biome: 1, kind: RoomKind::Combat },
        WorldSpec { name: "CITADEL KEEP", gx: 2, gy: 0, biome: 1, kind: RoomKind::Boss },
        WorldSpec { name: "RELIC ALCOVE", gx: 3, gy: 0, biome: 1, kind: RoomKind::Treasure },
        // 2. SUNKEN CRYPT (Unlocked via FROST PRISM from Boss 1!)
        WorldSpec { name: "FLOODED DESCENT", gx: -1, gy: 0, biome: 2, kind: RoomKind::Combat },
        WorldSpec { name: "CISTERN CROSSING", gx: -1, gy: 1, biome: 2, kind: RoomKind::Start },
        WorldSpec { name: "AQUEDUCT HALL", gx: -2, gy: 1, biome: 2, kind: RoomKind::Combat },
        WorldSpec { name: "TIDE SANCTUM", gx: -2, gy: 2, biome: 2, kind: RoomKind::Boss },
        WorldSpec { name: "TIDAL LOCK", gx: -1, gy: 2, biome: 2, kind: RoomKind::Start },
        // 3. CLOCKWORK VAULT (Unlocked past Boss 2 via CHAIN SPARK!)
        WorldSpec { name: "GEAR HALLWAY", gx: 0, gy: 2, biome: 3, kind: RoomKind::Combat },
        WorldSpec { name: "RELAY ATRIUM", gx: 1, gy: 2, biome: 3, kind: RoomKind::Start },
        WorldSpec { name: "DYNAMO VAULT", gx: 1, gy: 1, biome: 3, kind: RoomKind::Treasure },
        WorldSpec { name: "PENDULUM FOUNDRY", gx: 2, gy: 2, biome: 3, kind: RoomKind::Boss },
        WorldSpec { name: "FURNACE BRIDGE", gx: 3, gy: 2, biome: 3, kind: RoomKind::Start },
        // 4. CINDER SANCTUM (Unlocked past Boss 3 via SUNFIRE CORE!)
        WorldSpec { name: "EMBER SHAFT", gx: 3, gy: 1, biome: 4, kind: RoomKind::Start },
        WorldSpec { name: "CRUCIBLE GAUNTLET", gx: 4, gy: 1, biome: 4, kind: RoomKind::Combat },
        WorldSpec { name: "CINDER THRONE", gx: 4, gy: 0, biome: 4, kind: RoomKind::Boss },
        // 5. SOLAR SPIRE (Unlocked above GRAND NAVE with 3 Seals!)
        WorldSpec { name: "SPIRE ASCENT", gx: 0, gy: -2, biome: 5, kind: RoomKind::Start },
        WorldSpec { name: "SOLAR SANCTUM", gx: 0, gy: -3, biome: 5, kind: RoomKind::Boss },
        // Extra side lookout past Cinder? Wait: let's add a tiny hidden crypt alcove off Aqueduct or keep 21?
        WorldSpec { name: "SUNLESS GROTTO", gx: -3, gy: 1, biome: 2, kind: RoomKind::Treasure },
    ];

    // Explicit reciprocal world edges — NO accidental cross-biome leaks from grid adjacency!
    let edges: &[((i32, i32), (i32, i32))] = &[
        // Dusk Citadel (Hub)
        ((0, 0), (0, -1)),   // Citadel Gate <-> Grand Nave
        ((0, 0), (0, 1)),    // Citadel Gate [SOLAR] <-> Citadel Cellar
        ((0, 0), (1, 0)),    // Citadel Gate <-> East Cloister
        ((1, 0), (2, 0)),    // East Cloister <-> Citadel Keep (Boss 1)
        ((2, 0), (3, 0)),    // Citadel Keep <-> Relic Alcove (Wind Boots!)
        // Citadel <-> Sunken Crypt
        ((0, 0), (-1, 0)),   // Citadel Gate [FROST] <-> Flooded Descent
        ((-1, 0), (-1, 1)),  // Flooded Descent <-> Cistern Crossing (Shrine)
        ((-1, 1), (-2, 1)),  // Cistern Crossing <-> Aqueduct Hall
        ((-2, 1), (-3, 1)),  // Aqueduct Hall <-> Sunless Grotto
        ((-2, 1), (-2, 2)),  // Aqueduct Hall <-> Tide Sanctum (Boss 2)
        ((-2, 2), (-1, 2)),  // Tide Sanctum <-> Tidal Lock
        ((-1, 2), (-1, 1)),  // Tidal Lock <-> Cistern Crossing (shortcut!)
        // Sunken Crypt <-> Clockwork Vault
        ((-1, 2), (0, 2)),   // Tidal Lock [SPARK] <-> Gear Hallway
        ((0, 2), (1, 2)),    // Gear Hallway <-> Relay Atrium (Shrine)
        ((1, 2), (1, 1)),    // Relay Atrium <-> Dynamo Vault (optional!)
        ((1, 2), (2, 2)),    // Relay Atrium <-> Pendulum Foundry (Boss 3)
        ((2, 2), (3, 2)),    // Pendulum Foundry <-> Furnace Bridge
        // Clockwork Vault <-> Cinder Sanctum
        ((3, 2), (3, 1)),    // Furnace Bridge [SOLAR] <-> Ember Shaft (Shrine)
        ((3, 1), (4, 1)),    // Ember Shaft <-> Crucible Gauntlet
        ((4, 1), (4, 0)),    // Crucible Gauntlet <-> Cinder Throne (Boss 4)
        ((4, 0), (3, 0)),    // Cinder Throne <-> Relic Alcove [SOLAR] shortcut!
        // Grand Nave <-> Solar Spire
        ((0, -1), (0, -2)),  // Grand Nave [3 SEALS] <-> Spire Ascent (Shrine)
        ((0, -2), (0, -3)),  // Spire Ascent <-> Solar Sanctum (Final Boss)
    ];
    let connected = |a: (i32, i32), b: (i32, i32)| {
        edges.iter().any(|&(u, v)| (u == a && v == b) || (u == b && v == a))
    };

    let mut rooms = Vec::with_capacity(specs.len());
    for (id, sp) in specs.iter().enumerate() {
        let here = (sp.gx, sp.gy);
        let door_l = connected(here, (sp.gx - 1, sp.gy));
        let door_r = connected(here, (sp.gx + 1, sp.gy));
        let door_u = connected(here, (sp.gx, sp.gy - 1));
        let door_d = connected(here, (sp.gx, sp.gy + 1));
        let (rw, rh, l_row, r_row) = match (sp.gx, sp.gy) {
            (1, 0) | (-2, 1) | (0, 2) => (60, 17, 11, 11), // Wide 960x270 scrolling halls!
            (-1, 0) => (30, 34, 28, 11),                   // Tall Crypt shaft (enter right-top, descend!)
            (0, -2) => (30, 34, 28, 28),                   // Tall Solar Spire climb!
            _ => (ROOM_W, ROOM_H, 11, 11),
        };
        let u_col = rw / 2 - 2;
        let d_col = rw / 2 - 2;
        let mut tiles = base_box_sz(rw, rh, door_l, door_r, door_u, door_d, l_row, r_row, u_col, d_col);

        let mut spawns = Vec::new();
        let mut pedestals = Vec::new();
        let mut urns = vec![
            Urn { x: 60.0, y: (rh - 2) as f32 * 16.0, broken: false },
            Urn { x: (rw - 4) as f32 * 16.0, y: (rh - 2) as f32 * 16.0, broken: false },
        ];
        let mut shrine = None;
        let mut merchant = None;
        let mut gates = Vec::new();
        let mut torches = vec![(84, 152), (396, 152)];
        let mut boss_id = None;
        let mut seal_bit = None;
        let mut boss_boon = None;
        let mut boss_name = "";

        match (sp.gx, sp.gy) {
            // ── 1. DUSK CITADEL ────────────────────────────────────────────
            (0, 0) => {
                // Citadel Gate: Hub Shrine + Hollow Knight-style Merchant stall (clear of the Solar grate!)
                shrine = Some((148.0, 240.0));
                merchant = Some((336.0, 240.0));
                pedestals.push(Pedestal {
                    kind: PedestalKind::SoulOrb,
                    x: 374.0,
                    y: 240.0,
                    price: 12,
                    taken: false,
                    shop_bit: None,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::VitalChalice),
                    x: 410.0,
                    y: 240.0,
                    price: 28,
                    taken: false,
                    shop_bit: Some(0),
                });
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Left, kind: GateKind::Frost, flag_id: 0 });
                gates.push(RoomGate { side: DoorSide::Down, kind: GateKind::Solar, flag_id: 4 });
                torches = vec![(96, 136), (176, 180), (304, 180), (384, 136)];
            }
            (0, -1) => {
                // Grand Nave: Monumental 3-Seal Gate blocking Solar Spire!
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Up, kind: GateKind::ThreeSeals, flag_id: 3 });
                torches = vec![(112, 110), (168, 70), (312, 70), (368, 110)];
                urns.clear();
            }
            (0, 1) => {
                // Citadel Cellar (secret behind Solar Gate below Hub!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::BrambleRing),
                    x: 164.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                    shop_bit: None,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::VitalChalice),
                    x: 316.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                    shop_bit: None,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 240.0, y: 240.0, is_elite: true });
            }
            (1, 0) => {
                // East Cloister (WIDE 60x17 opening room): clean readable intro with 3 spaced enemies!
                fill_sz(&mut tiles, rw, rh, 8, 12, 13, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 10, 24, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 27, 11, 30, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 25, 10, 32, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 24, 12, 26, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 31, 12, 34, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 38, 11, 45, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 49, 12, 54, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 19, 14, 24, 14, RoomTile::Spike);
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 220.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 464.0, y: 10.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 740.0, y: 11.0 * 16.0, is_elite: false });
                torches = vec![(140, 148), (340, 136), (560, 136), (820, 148)];
            }
            (2, 0) => {
                // Citadel Keep (BOSS 1: IRON SENTINEL -> rewards FROST PRISM, opens right to Relic Alcove!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::IronSentinel, x: 340.0, y: 240.0, is_elite: false });
                boss_id = Some(0);
                boss_boon = Some(ItemId::FrostPrism);
                boss_name = "IRON SENTINEL";
                urns.clear();
            }
            (3, 0) => {
                // Relic Alcove past Boss 1! Rewards WIND BOOTS (Double Jump) + locked Solar shortcut from Cinder!
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::WindBoots),
                    x: 240.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                    shop_bit: None,
                });
                gates.push(RoomGate { side: DoorSide::Right, kind: GateKind::Solar, flag_id: 5 });
                torches = vec![(100, 140), (380, 140)];
            }

            // ── 2. SUNKEN CRYPT (West of Hub through Frost Gate!) ──────────
            (-1, 0) => {
                // Flooded Descent (TALL 30x34 shaft — enter top-right, easy <=3-tile climb both ways!)
                fill_sz(&mut tiles, rw, rh, 21, 15, 28, 15, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 11, 18, 19, 18, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 4, 21, 11, 21, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 14, 24, 22, 24, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 27, 25, 27, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 6, 29, 14, 29, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 19, 30, 26, 30, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 5, 31, 9, 31, RoomTile::Spike);
                fill_sz(&mut tiles, rw, rh, 20, 31, 24, 31, RoomTile::Spike);
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 128.0, y: 21.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 260.0, y: 280.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 32.0 * 16.0, is_elite: false });
                torches = vec![(80, 140), (400, 180), (96, 360), (384, 420)];
            }
            (-1, 1) => {
                // Cistern Crossing (Crypt Save Shrine + shortcut loop up from Tidal Lock!)
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                torches = vec![(88, 128), (392, 128)];
            }
            (-2, 1) => {
                // Aqueduct Hall (WIDE 60x17 Crypt gauntlet with spikes & snipers guarding chokepoints!)
                fill_sz(&mut tiles, rw, rh, 8, 11, 14, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 14, 26, 14, RoomTile::Spike);
                fill_sz(&mut tiles, rw, rh, 20, 10, 28, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 31, 11, 34, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 28, 12, 30, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 35, 12, 38, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 32, 9, 40, 9, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 44, 10, 50, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 42, 14, 50, 14, RoomTile::Spike);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 210.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 390.0, y: 80.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 560.0, y: 9.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 760.0, y: 10.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 840.0, y: 240.0, is_elite: true });
                torches = vec![(140, 140), (380, 130), (620, 130), (820, 140)];
            }
            (-3, 1) => {
                // Sunless Grotto (Optional Crypt side alcove: Twin Focus!)
                fill(&mut tiles, 6, 11, 11, 11, RoomTile::Platform);
                fill(&mut tiles, 18, 11, 23, 11, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::TwinFocus),
                    x: 240.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                    shop_bit: None,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 160.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 320.0, y: 92.0, is_elite: false });
            }
            (-2, 2) => {
                // Tide Sanctum (BOSS 2: TIDE ARCHON -> rewards CHAIN SPARK + Crypt Seal 1/3!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::PyroArchon, x: 320.0, y: 114.0, is_elite: false });
                boss_id = Some(1);
                seal_bit = Some(0);
                boss_boon = Some(ItemId::ChainSpark);
                boss_name = "TIDE ARCHON";
                urns.clear();
            }
            (-1, 2) => {
                // Tidal Lock (Past Boss 2! SPARK GATE right -> Clockwork Vault; UP -> Cistern Shrine shortcut!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Right, kind: GateKind::Spark, flag_id: 1 });
                torches = vec![(100, 140), (380, 140)];
            }

            // ── 3. CLOCKWORK VAULT (East past Tidal Lock Spark Gate!) ──────
            (0, 2) => {
                // Gear Hallway (WIDE 60x17 gallery!)
                fill_sz(&mut tiles, rw, rh, 12, 12, 13, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 24, 12, 25, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 36, 12, 37, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 48, 12, 49, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 10, 10, 15, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 22, 9, 28, 9, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 34, 10, 40, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 46, 9, 52, 9, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 280.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 400.0, y: 9.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 560.0, y: 80.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 760.0, y: 9.0 * 16.0, is_elite: true });
                torches = vec![(140, 140), (360, 130), (600, 130), (820, 140)];
            }
            (1, 2) => {
                // Relay Atrium (Clockwork Save Shrine + travelling Merchant!)
                shrine = Some((156.0, 240.0));
                merchant = Some((316.0, 240.0));
                pedestals.push(Pedestal {
                    kind: PedestalKind::NovaFlask,
                    x: 356.0,
                    y: 240.0,
                    price: 16,
                    taken: false,
                    shop_bit: None,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::SwiftMantle),
                    x: 396.0,
                    y: 240.0,
                    price: 34,
                    taken: false,
                    shop_bit: Some(1),
                });
                fill(&mut tiles, 5, 12, 9, 12, RoomTile::Platform);
                fill(&mut tiles, 20, 12, 24, 12, RoomTile::Platform);
                torches = vec![(100, 140), (380, 140)];
            }
            (1, 1) => {
                // Dynamo Vault (Optional Clockwork upgrade room: Ricochet Rune!)
                fill(&mut tiles, 5, 11, 10, 11, RoomTile::Platform);
                fill(&mut tiles, 19, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::RicochetRune),
                    x: 240.0,
                    y: 8.0 * 16.0,
                    price: 0,
                    taken: false,
                    shop_bit: None,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 112.0, y: 11.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 340.0, y: 240.0, is_elite: false });
            }
            (2, 2) => {
                // Pendulum Foundry (BOSS 3: CLOCKWORK SENTINEL -> rewards SUNFIRE CORE + Clockwork Seal 2/3!)
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::IronSentinel, x: 340.0, y: 240.0, is_elite: false });
                boss_id = Some(2);
                seal_bit = Some(1);
                boss_boon = Some(ItemId::SunfireCore);
                boss_name = "CLOCKWORK SENTINEL";
                urns.clear();
            }
            (3, 2) => {
                // Furnace Bridge (Past Boss 3! SOLAR GATE UP -> Cinder Sanctum!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Up, kind: GateKind::Solar, flag_id: 2 });
                torches = vec![(96, 136), (384, 136)];
            }

            // ── 4. CINDER SANCTUM (North past Furnace Bridge Solar Gate!) ──
            (3, 1) => {
                // Ember Shaft (Cinder Save Shrine!)
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                torches = vec![(80, 110), (180, 175), (300, 175), (400, 110)];
            }
            (4, 1) => {
                // Crucible Gauntlet (Final trial before Cinder Throne!)
                fill(&mut tiles, 5, 14, 10, 14, RoomTile::Spike);
                fill(&mut tiles, 19, 14, 24, 14, RoomTile::Spike);
                fill(&mut tiles, 5, 11, 11, 11, RoomTile::Platform);
                fill(&mut tiles, 18, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 120.0, y: 11.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 340.0, y: 90.0, is_elite: true });
            }
            (4, 0) => {
                // Cinder Throne (BOSS 4: CINDER ARCHON -> rewards PRISM SPLIT + Cinder Seal 3/3! Loops left to Relic Alcove!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 13, 17, 13, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::PyroArchon, x: 320.0, y: 114.0, is_elite: true });
                boss_id = Some(3);
                seal_bit = Some(2);
                boss_boon = Some(ItemId::PrismSplit);
                boss_name = "CINDER ARCHON";
                urns.clear();
            }

            // ── 5. SOLAR SPIRE (North past Grand Nave 3-Seal Gate!) ────────
            (0, -2) => {
                // Spire Ascent (TALL 30x34 cathedral climb + final Save Shrine — easy 3-tile climb steps!)
                shrine = Some((240.0, 32.0 * 16.0));
                fill_sz(&mut tiles, rw, rh, 4, 29, 11, 29, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 26, 25, 26, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 7, 23, 14, 23, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 17, 20, 25, 20, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 6, 17, 13, 17, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 16, 14, 23, 14, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 11, 12, 18, 12, RoomTile::Platform);
                torches = vec![(76, 440), (404, 440), (76, 260), (404, 260), (76, 120), (404, 120)];
                urns.clear();
            }
            _ => {
                // Solar Sanctum (0, -3): TRUE FINAL BOSS — SOLAR SOVEREIGN!
                fill(&mut tiles, 4, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::SolarSovereign, x: 240.0, y: 104.0, is_elite: false });
                boss_id = Some(4);
                boss_name = "SOLAR SOVEREIGN";
                torches = vec![(64, 96), (416, 96), (64, 188), (416, 188)];
                urns.clear();
            }
        }

        carve_doors_sz(&mut tiles, rw, rh, door_l, door_r, door_u, door_d, l_row, r_row, u_col, d_col);

        let cleared = spawns.is_empty();
        rooms.push(WorldRoom {
            id,
            name: sp.name,
            biome: sp.biome,
            gx: sp.gx,
            gy: sp.gy,
            w: rw,
            h: rh,
            kind: sp.kind,
            tiles,
            door_l,
            door_r,
            door_u,
            door_d,
            door_l_row: l_row,
            door_r_row: r_row,
            door_u_col: u_col,
            door_d_col: d_col,
            cleared,
            visited: id == 0,
            spawns,
            pedestals,
            urns,
            shrine,
            merchant,
            gates,
            torches,
            boss_id,
            seal_bit,
            boss_boon,
            boss_name,
        });
    }

    rooms
}
