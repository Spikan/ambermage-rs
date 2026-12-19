//! Handcrafted interconnected 19-room Metroidvania world across 5 distinct biomes:
//! Dusk Citadel (Hub), Sunken Crypt, Clockwork Vault, Cinder Sanctum, and Solar Spire.
//!
//! Progression loop:
//!   - West Cloister (-1, 0)       -> WIND BOOTS (Double Jump)
//!   - Sunken Crypt (-3, 1)        -> FROST PRISM (breaks Frost Gates) -> Tide Archon (Seal 1)
//!   - Clockwork Vault (3, -1)     -> CHAIN SPARK (powers Relay Gates) -> Clockwork Sentinel (Seal 2)
//!   - Cinder Sanctum (3, 2)       -> SUNFIRE CORE (shatters Solar Barriers) -> Cinder Archon (Seal 3)
//!   - Citadel Cellar (0, 1)       -> Optional secret behind Solar Barrier (Bramble Ring + Vital Chalice)
//!   - Grand Nave (0, -1)          -> 3-Seal Gate -> Solar Spire -> SOLAR SOVEREIGN finale!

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
    /// Top tile row of the 4-tile-tall left/right doorway (`h - 6` by default).
    pub door_l_row: usize,
    pub door_r_row: usize,
    /// Left tile column of the 4-tile-wide up/down doorway (`w/2 - 2` by default).
    pub door_u_col: usize,
    pub door_d_col: usize,
    pub cleared: bool,
    pub visited: bool,
    pub spawns: Vec<EnemySpawn>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<Urn>,
    pub shrine: Option<(f32, f32)>,
    pub gates: Vec<RoomGate>,
    pub torches: Vec<(i32, i32)>,
    /// 0 = Crypt Seal, 1 = Clockwork Seal, 2 = Cinder Seal, 3 = Final Boss Victory!
    pub seal_reward: Option<u8>,
    pub boss_name: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSpec {
    pub name: &'static str,
    pub gx: i32,
    pub gy: i32,
    pub biome: u32,
    pub kind: RoomKind,
}

fn fill_sz(tiles: &mut [RoomTile], rw: usize, rh: usize, x0: usize, y0: usize, x1: usize, y1: usize, t: RoomTile) {
    for y in y0..=y1.min(rh - 1) {
        for x in x0..=x1.min(rw - 1) {
            tiles[y * rw + x] = t;
        }
    }
}

fn fill(tiles: &mut [RoomTile], x0: usize, y0: usize, x1: usize, y1: usize, t: RoomTile) {
    fill_sz(tiles, ROOM_W, ROOM_H, x0, y0, x1, y1, t);
}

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
        fill_sz(tiles, rw, rh, u_col.saturating_sub(1), 6, u_col + 4, 6, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col.saturating_sub(3), 10, u_col + 1, 10, RoomTile::Platform);
        fill_sz(tiles, rw, rh, u_col + 2, 10, u_col + 6, 10, RoomTile::Platform);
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
    let specs: [WorldSpec; 23] = [
        // Dusk Citadel (Hub, biome 1)
        WorldSpec { name: "CITADEL GATE", gx: 0, gy: 0, biome: 1, kind: RoomKind::Start },
        WorldSpec { name: "WEST CLOISTER", gx: -1, gy: 0, biome: 1, kind: RoomKind::Treasure },
        WorldSpec { name: "EAST CAUSEWAY", gx: 1, gy: 0, biome: 1, kind: RoomKind::Combat },
        WorldSpec { name: "GRAND NAVE", gx: 0, gy: -1, biome: 1, kind: RoomKind::Start },
        WorldSpec { name: "CITADEL CELLAR", gx: 0, gy: 1, biome: 1, kind: RoomKind::Treasure },
        // Sunken Crypt (biome 2)
        WorldSpec { name: "FLOODED DESCENT", gx: -2, gy: 0, biome: 2, kind: RoomKind::Combat },
        WorldSpec { name: "CISTERN CROSSING", gx: -2, gy: 1, biome: 2, kind: RoomKind::Start },
        WorldSpec { name: "PRISM VAULT", gx: -3, gy: 1, biome: 2, kind: RoomKind::Treasure },
        WorldSpec { name: "FLOODED NAVE", gx: -3, gy: 2, biome: 2, kind: RoomKind::Combat },
        WorldSpec { name: "TIDE SANCTUM", gx: -2, gy: 2, biome: 2, kind: RoomKind::Boss },
        // Clockwork Vault (biome 3)
        WorldSpec { name: "GEAR HALLWAY", gx: 2, gy: 0, biome: 3, kind: RoomKind::Combat },
        WorldSpec { name: "RELAY ATRIUM", gx: 3, gy: 0, biome: 3, kind: RoomKind::Start },
        WorldSpec { name: "DYNAMO CHAMBER", gx: 3, gy: -1, biome: 3, kind: RoomKind::Treasure },
        WorldSpec { name: "COGWORK GALLERY", gx: 4, gy: -1, biome: 3, kind: RoomKind::Combat },
        WorldSpec { name: "PENDULUM FOUNDRY", gx: 4, gy: 0, biome: 3, kind: RoomKind::Boss },
        // Cinder Sanctum (biome 4)
        WorldSpec { name: "EMBER SHAFT", gx: 2, gy: 1, biome: 4, kind: RoomKind::Start },
        WorldSpec { name: "ASHEN CATACOMB", gx: 3, gy: 1, biome: 4, kind: RoomKind::Combat },
        WorldSpec { name: "CRUCIBLE APPROACH", gx: 2, gy: 2, biome: 4, kind: RoomKind::Combat },
        WorldSpec { name: "HEARTH FORGE", gx: 3, gy: 2, biome: 4, kind: RoomKind::Treasure },
        WorldSpec { name: "CINDER THRONE", gx: 4, gy: 2, biome: 4, kind: RoomKind::Boss },
        // Solar Spire (biome 5)
        WorldSpec { name: "SPIRE ASCENT", gx: 0, gy: -2, biome: 5, kind: RoomKind::Start },
        WorldSpec { name: "ECLIPSE GALLERY", gx: 0, gy: -3, biome: 5, kind: RoomKind::Combat },
        WorldSpec { name: "SOLAR SANCTUM", gx: 0, gy: -4, biome: 5, kind: RoomKind::Boss },
    ];

    let coords: Vec<(i32, i32)> = specs.iter().map(|s| (s.gx, s.gy)).collect();
    let has = |x: i32, y: i32| coords.contains(&(x, y));

    let mut rooms = Vec::with_capacity(specs.len());
    for (id, sp) in specs.iter().enumerate() {
        let door_l = has(sp.gx - 1, sp.gy);
        let door_r = has(sp.gx + 1, sp.gy);
        let door_u = has(sp.gx, sp.gy - 1);
        let door_d = has(sp.gx, sp.gy + 1);
        // Flagship scrolling rooms: wide 2-screen halls & tall 2-screen vertical shafts!
        let (rw, rh, l_row, r_row) = match (sp.gx, sp.gy) {
            (-1, 0) | (1, 0) | (2, 0) => (60, 17, 11, 11), // Wide 960x270 scrolling halls!
            (-2, 0) => (30, 34, 28, 11),                   // Tall 480x540 Crypt shaft (enter top-right, descend!)
            (0, -2) => (30, 34, 28, 28),                   // Tall 480x540 Solar Spire climb!
            _ => (ROOM_W, ROOM_H, 11, 11),
        };
        let u_col = rw / 2 - 2;
        let d_col = rw / 2 - 2;
        let mut tiles = base_box_sz(rw, rh, door_l, door_r, door_u, door_d, l_row, r_row, u_col, d_col);
        let mut spawns = Vec::new();
        let mut pedestals = Vec::new();
        let mut urns = vec![
            Urn { x: 60.0, y: 240.0, broken: false },
            Urn { x: 420.0, y: 240.0, broken: false },
        ];
        let mut shrine = None;
        let mut gates = Vec::new();
        let mut torches = vec![(84, 152), (396, 152)];
        let mut seal_reward = None;
        let mut boss_name = "";

        match (sp.gx, sp.gy) {
            // ── DUSK CITADEL (HUB) ─────────────────────────────────────────
            (0, 0) => {
                // Citadel Gate: Save Shrine + clear sightlines to Left (boots), Right (east), Up (Solar Seal), Down (secret!)
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Down, kind: GateKind::Solar, flag_id: 4 });
                torches = vec![(96, 136), (176, 180), (304, 180), (384, 136)];
            }
            (-1, 0) => {
                // West Cloister (WIDE 60x17 hall!): sweeping approach to the glowing Wind Boots pedestal!
                fill_sz(&mut tiles, rw, rh, 8, 12, 13, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 10, 23, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 27, 9, 33, 9, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 38, 11, 44, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 49, 12, 54, 12, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 20, 14, 24, 14, RoomTile::Spike);
                fill_sz(&mut tiles, rw, rh, 36, 14, 39, 14, RoomTile::Spike);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::WindBoots),
                    x: 480.0,
                    y: 9.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 480.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 740.0, y: 240.0, is_elite: false });
                torches = vec![(140, 148), (320, 132), (480, 110), (660, 132), (840, 148)];
                urns = vec![
                    Urn { x: 80.0, y: 240.0, broken: false },
                    Urn { x: 480.0, y: 240.0, broken: false },
                    Urn { x: 880.0, y: 240.0, broken: false },
                ];
            }
            (1, 0) => {
                // East Causeway (WIDE 60x17 bridge!): double-jump parapet leading to Clockwork Vault!
                fill_sz(&mut tiles, rw, rh, 12, 11, 17, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 26, 7, 30, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 21, 11, 25, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 31, 11, 35, 11, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 25, 6, 31, 6, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 40, 10, 46, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 49, 12, 54, 12, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 220.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 440.0, y: 80.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 690.0, y: 10.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 780.0, y: 240.0, is_elite: false });
                torches = vec![(120, 148), (340, 136), (560, 136), (820, 148)];
                urns = vec![
                    Urn { x: 84.0, y: 240.0, broken: false },
                    Urn { x: 880.0, y: 240.0, broken: false },
                ];
            }
            (0, -1) => {
                // Grand Nave: Monumental 3-Seal Gate blocking the Solar Spire!
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Up, kind: GateKind::ThreeSeals, flag_id: 3 });
                torches = vec![(112, 110), (168, 70), (312, 70), (368, 110)];
                urns.clear();
            }
            (0, 1) => {
                // Citadel Cellar: Secret reward behind Solar Barrier below Citadel Gate!
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::BrambleRing),
                    x: 164.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::VitalChalice),
                    x: 316.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 240.0, y: 240.0, is_elite: true });
            }

            // ── SUNKEN CRYPT ───────────────────────────────────────────────
            (-2, 0) => {
                // Flooded Descent (TALL 30x34 shaft!): enter top-right, descend stepped Crypt ledges!
                fill_sz(&mut tiles, rw, rh, 21, 15, 28, 15, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 12, 18, 19, 18, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 4, 21, 11, 21, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 14, 24, 22, 24, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 6, 28, 12, 28, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 18, 28, 24, 28, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 5, 31, 9, 31, RoomTile::Spike);
                fill_sz(&mut tiles, rw, rh, 20, 31, 24, 31, RoomTile::Spike);
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 128.0, y: 21.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 260.0, y: 280.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 32.0 * 16.0, is_elite: false });
                torches = vec![(80, 140), (400, 180), (96, 360), (384, 420)];
                urns = vec![Urn { x: 48.0, y: 32.0 * 16.0, broken: false }, Urn { x: 432.0, y: 32.0 * 16.0, broken: false }];
            }
            (-2, 1) => {
                // Cistern Crossing: Crypt Save Shrine + Frost Gate leading down to Tide Sanctum!
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Down, kind: GateKind::Frost, flag_id: 0 });
                torches = vec![(88, 128), (392, 128)];
            }
            (-3, 1) => {
                // Prism Vault: FROST PRISM relic guarded by Crypt defenders!
                fill(&mut tiles, 5, 12, 9, 12, RoomTile::Platform);
                fill(&mut tiles, 12, 9, 17, 9, RoomTile::Platform);
                fill(&mut tiles, 6, 14, 10, 14, RoomTile::Spike);
                fill(&mut tiles, 19, 14, 23, 14, RoomTile::Spike);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::FrostPrism),
                    x: 116.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 240.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 160.0, y: 92.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 356.0, y: 240.0, is_elite: false });
            }
            (-3, 2) => {
                // Flooded Nave: aquatic gauntlet linking Prism Vault straight to Tide Sanctum!
                fill(&mut tiles, 5, 14, 10, 14, RoomTile::Spike);
                fill(&mut tiles, 19, 14, 24, 14, RoomTile::Spike);
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 9, 17, 9, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 240.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 112.0, y: 11.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 356.0, y: 92.0, is_elite: false });
            }
            (-2, 2) => {
                // Tide Sanctum (BOSS 1: Tide Archon -> Crypt Seal!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::PyroArchon, x: 320.0, y: 114.0, is_elite: false });
                seal_reward = Some(0);
                boss_name = "TIDE ARCHON";
                urns.clear();
            }

            // ── CLOCKWORK VAULT ────────────────────────────────────────────
            (2, 0) => {
                // Gear Hallway (WIDE 60x17 gallery!): brass pillars, cover fighting & exit down to Cinder!
                fill_sz(&mut tiles, rw, rh, 12, 12, 13, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 24, 12, 25, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 36, 12, 37, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 48, 12, 49, 14, RoomTile::Solid);
                fill_sz(&mut tiles, rw, rh, 10, 10, 15, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 22, 9, 28, 9, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 34, 10, 40, 10, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 46, 9, 52, 9, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 280.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 400.0, y: 9.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 560.0, y: 80.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 760.0, y: 9.0 * 16.0, is_elite: true });
                torches = vec![(140, 140), (360, 130), (600, 130), (820, 140)];
                urns = vec![Urn { x: 80.0, y: 240.0, broken: false }, Urn { x: 880.0, y: 240.0, broken: false }];
            }
            (3, 0) => {
                // Relay Atrium: Clockwork Save Shrine + Spark Gate leading right to Boss!
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 5, 12, 9, 12, RoomTile::Platform);
                fill(&mut tiles, 20, 12, 24, 12, RoomTile::Platform);
                gates.push(RoomGate { side: DoorSide::Right, kind: GateKind::Spark, flag_id: 1 });
                torches = vec![(100, 140), (380, 140)];
            }
            (3, -1) => {
                // Dynamo Chamber: CHAIN SPARK relic + elevated sniper battle
                fill(&mut tiles, 5, 11, 10, 11, RoomTile::Platform);
                fill(&mut tiles, 19, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 11, 8, 18, 8, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::ChainSpark),
                    x: 240.0,
                    y: 8.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 112.0, y: 11.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 340.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 210.0, y: 92.0, is_elite: false });
            }
            (4, -1) => {
                // Cogwork Gallery: elevated brass catwalk linking Dynamo Chamber to Pendulum Foundry!
                fill(&mut tiles, 7, 12, 8, 14, RoomTile::Solid);
                fill(&mut tiles, 21, 12, 22, 14, RoomTile::Solid);
                fill(&mut tiles, 5, 10, 11, 10, RoomTile::Platform);
                fill(&mut tiles, 18, 10, 24, 10, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 240.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 120.0, y: 10.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 340.0, y: 88.0, is_elite: false });
            }
            (4, 0) => {
                // Pendulum Foundry (BOSS 2: Clockwork Sentinel -> Clockwork Seal!)
                fill(&mut tiles, 4, 11, 8, 11, RoomTile::Platform);
                fill(&mut tiles, 21, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::IronSentinel, x: 340.0, y: 240.0, is_elite: false });
                seal_reward = Some(1);
                boss_name = "CLOCKWORK SENTINEL";
                urns.clear();
            }

            // ── CINDER SANCTUM ─────────────────────────────────────────────
            (2, 1) => {
                // Ember Shaft: Cinder Save Shrine + descent warning
                shrine = Some((240.0, 240.0));
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                torches = vec![(80, 110), (180, 175), (300, 175), (400, 110)];
            }
            (3, 1) => {
                // Ashen Catacomb: upper ember loop above Hearth Forge!
                fill(&mut tiles, 6, 14, 10, 14, RoomTile::Spike);
                fill(&mut tiles, 19, 14, 23, 14, RoomTile::Spike);
                fill(&mut tiles, 6, 11, 12, 11, RoomTile::Platform);
                fill(&mut tiles, 17, 11, 23, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 136.0, y: 11.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 340.0, y: 11.0 * 16.0, is_elite: false });
            }
            (2, 2) => {
                // Crucible Approach: intense ember lane + optional Ricochet Rune
                fill(&mut tiles, 5, 14, 10, 14, RoomTile::Spike);
                fill(&mut tiles, 19, 14, 24, 14, RoomTile::Spike);
                fill(&mut tiles, 6, 11, 11, 11, RoomTile::Platform);
                fill(&mut tiles, 18, 11, 23, 11, RoomTile::Platform);
                fill(&mut tiles, 13, 8, 16, 8, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::RicochetRune),
                    x: 240.0,
                    y: 8.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 240.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 132.0, y: 11.0 * 16.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 340.0, y: 90.0, is_elite: false });
            }
            (3, 2) => {
                // Hearth Forge: SUNFIRE CORE relic + Solar Barrier guarding Cinder Throne!
                fill(&mut tiles, 6, 11, 10, 11, RoomTile::Platform);
                fill(&mut tiles, 19, 11, 23, 11, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::SunfireCore),
                    x: 240.0,
                    y: 240.0,
                    price: 0,
                    taken: false,
                });
                gates.push(RoomGate { side: DoorSide::Right, kind: GateKind::Solar, flag_id: 2 });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 140.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 330.0, y: 96.0, is_elite: true });
            }
            (4, 2) => {
                // Cinder Throne (BOSS 3: Cinder Archon -> Cinder Seal!)
                fill(&mut tiles, 5, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 13, 17, 13, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::PyroArchon, x: 320.0, y: 114.0, is_elite: true });
                seal_reward = Some(2);
                boss_name = "CINDER ARCHON";
                urns.clear();
            }

            // ── SOLAR SPIRE (FINALE) ───────────────────────────────────────
            (0, -2) => {
                // Spire Ascent (TALL 30x34 cathedral climb!): Save Shrine at base -> double-jump climb!
                shrine = Some((240.0, 32.0 * 16.0));
                fill_sz(&mut tiles, rw, rh, 4, 28, 10, 28, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 19, 25, 25, 25, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 7, 21, 14, 21, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 17, 18, 25, 18, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 5, 14, 12, 14, RoomTile::Platform);
                fill_sz(&mut tiles, rw, rh, 11, 10, 18, 10, RoomTile::Platform);
                torches = vec![(76, 440), (404, 440), (76, 260), (404, 260), (76, 120), (404, 120)];
                urns.clear();
            }
            (0, -3) => {
                // Eclipse Gallery: final elite gauntlet guarding the Prism Split upgrade before the Sovereign!
                fill(&mut tiles, 5, 11, 10, 11, RoomTile::Platform);
                fill(&mut tiles, 19, 11, 24, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::PrismSplit),
                    x: 240.0,
                    y: 8.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 140.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 340.0, y: 240.0, is_elite: true });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 240.0, y: 92.0, is_elite: true });
                torches = vec![(76, 120), (404, 120), (140, 176), (340, 176)];
                urns.clear();
            }
            _ => {
                // Solar Sanctum (0, -4): TRUE FINAL BOSS — SOLAR SOVEREIGN!
                fill(&mut tiles, 4, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 25, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 8, 17, 8, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::SolarSovereign, x: 240.0, y: 104.0, is_elite: false });
                seal_reward = Some(3);
                boss_name = "SOLAR SOVEREIGN";
                torches = vec![(64, 96), (416, 96), (64, 188), (416, 188)];
                urns.clear();
            }
        }

        // Guarantee doorways remain unobstructed after handcrafted placements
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
            gates,
            torches,
            seal_reward,
            boss_name,
        });
    }

    rooms
}
