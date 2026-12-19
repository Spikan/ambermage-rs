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
    pub kind: RoomKind,
    pub tiles: Vec<RoomTile>,
    pub door_l: bool,
    pub door_r: bool,
    pub door_u: bool,
    pub door_d: bool,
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

fn fill(tiles: &mut [RoomTile], x0: usize, y0: usize, x1: usize, y1: usize, t: RoomTile) {
    for y in y0..=y1.min(ROOM_H - 1) {
        for x in x0..=x1.min(ROOM_W - 1) {
            tiles[y * ROOM_W + x] = t;
        }
    }
}

fn base_box(door_l: bool, door_r: bool, door_u: bool, door_d: bool) -> Vec<RoomTile> {
    let mut tiles = vec![RoomTile::Air; ROOM_W * ROOM_H];
    for x in 0..ROOM_W {
        tiles[x] = RoomTile::Solid;
        tiles[ROOM_W + x] = RoomTile::Solid;
        tiles[15 * ROOM_W + x] = RoomTile::Solid;
        tiles[16 * ROOM_W + x] = RoomTile::Solid;
    }
    for y in 0..ROOM_H {
        tiles[y * ROOM_W] = RoomTile::Solid;
        tiles[y * ROOM_W + (ROOM_W - 1)] = RoomTile::Solid;
    }
    carve_doors(&mut tiles, door_l, door_r, door_u, door_d);
    tiles
}

fn carve_doors(tiles: &mut [RoomTile], door_l: bool, door_r: bool, door_u: bool, door_d: bool) {
    if door_l {
        for y in 11..=14 {
            tiles[y * ROOM_W] = RoomTile::Air;
            tiles[y * ROOM_W + 1] = RoomTile::Air;
        }
    }
    if door_r {
        for y in 11..=14 {
            tiles[y * ROOM_W + (ROOM_W - 1)] = RoomTile::Air;
            tiles[y * ROOM_W + (ROOM_W - 2)] = RoomTile::Air;
        }
    }
    if door_u {
        for x in 13..=16 {
            tiles[x] = RoomTile::Air;
            tiles[ROOM_W + x] = RoomTile::Air;
            tiles[2 * ROOM_W + x] = RoomTile::Air;
            tiles[3 * ROOM_W + x] = RoomTile::Air;
        }
        // Safe stepping platforms to climb up through ceiling doors
        fill(tiles, 12, 6, 17, 6, RoomTile::Platform);
        fill(tiles, 10, 10, 14, 10, RoomTile::Platform);
        fill(tiles, 15, 10, 19, 10, RoomTile::Platform);
    }
    if door_d {
        for x in 13..=16 {
            tiles[12 * ROOM_W + x] = RoomTile::Air;
            tiles[13 * ROOM_W + x] = RoomTile::Air;
            tiles[14 * ROOM_W + x] = RoomTile::Air;
            tiles[15 * ROOM_W + x] = RoomTile::Platform;
            tiles[16 * ROOM_W + x] = RoomTile::Air;
        }
    }
}

pub fn build_world() -> Vec<WorldRoom> {
    let specs: [WorldSpec; 19] = [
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
        WorldSpec { name: "TIDE SANCTUM", gx: -2, gy: 2, biome: 2, kind: RoomKind::Boss },
        // Clockwork Vault (biome 3)
        WorldSpec { name: "GEAR HALLWAY", gx: 2, gy: 0, biome: 3, kind: RoomKind::Combat },
        WorldSpec { name: "RELAY ATRIUM", gx: 3, gy: 0, biome: 3, kind: RoomKind::Start },
        WorldSpec { name: "DYNAMO CHAMBER", gx: 3, gy: -1, biome: 3, kind: RoomKind::Treasure },
        WorldSpec { name: "PENDULUM FOUNDRY", gx: 4, gy: 0, biome: 3, kind: RoomKind::Boss },
        // Cinder Sanctum (biome 4)
        WorldSpec { name: "EMBER SHAFT", gx: 2, gy: 1, biome: 4, kind: RoomKind::Start },
        WorldSpec { name: "CRUCIBLE APPROACH", gx: 2, gy: 2, biome: 4, kind: RoomKind::Combat },
        WorldSpec { name: "HEARTH FORGE", gx: 3, gy: 2, biome: 4, kind: RoomKind::Treasure },
        WorldSpec { name: "CINDER THRONE", gx: 4, gy: 2, biome: 4, kind: RoomKind::Boss },
        // Solar Spire (biome 5)
        WorldSpec { name: "SPIRE ASCENT", gx: 0, gy: -2, biome: 5, kind: RoomKind::Start },
        WorldSpec { name: "SOLAR SANCTUM", gx: 0, gy: -3, biome: 5, kind: RoomKind::Boss },
    ];

    let coords: Vec<(i32, i32)> = specs.iter().map(|s| (s.gx, s.gy)).collect();
    let has = |x: i32, y: i32| coords.contains(&(x, y));

    let mut rooms = Vec::with_capacity(specs.len());
    for (id, sp) in specs.iter().enumerate() {
        let door_l = has(sp.gx - 1, sp.gy);
        let door_r = has(sp.gx + 1, sp.gy);
        let door_u = has(sp.gx, sp.gy - 1);
        let door_d = has(sp.gx, sp.gy + 1);
        let mut tiles = base_box(door_l, door_r, door_u, door_d);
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
                // West Cloister: Wind Boots pedestal + gentle slime intro
                fill(&mut tiles, 6, 12, 10, 12, RoomTile::Platform);
                fill(&mut tiles, 19, 12, 23, 12, RoomTile::Platform);
                fill(&mut tiles, 13, 9, 16, 9, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::WindBoots),
                    x: 240.0,
                    y: 9.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 140.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 340.0, y: 240.0, is_elite: false });
            }
            (1, 0) => {
                // East Causeway: Elevated central wall nudging players to use Wind Boots (Double Jump)!
                fill(&mut tiles, 13, 7, 16, 14, RoomTile::Solid);
                fill(&mut tiles, 9, 11, 12, 11, RoomTile::Platform);
                fill(&mut tiles, 17, 11, 20, 11, RoomTile::Platform);
                fill(&mut tiles, 12, 6, 17, 6, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 120.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 360.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 240.0, y: 80.0, is_elite: false });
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
                // Flooded Descent: spike trenches & sniper positioning
                fill(&mut tiles, 6, 14, 9, 14, RoomTile::Spike);
                fill(&mut tiles, 20, 14, 23, 14, RoomTile::Spike);
                fill(&mut tiles, 5, 11, 10, 11, RoomTile::Platform);
                fill(&mut tiles, 19, 11, 24, 11, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 112.0, y: 11.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 280.0, y: 110.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::HopSlime, x: 210.0, y: 240.0, is_elite: false });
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
                // Gear Hallway: Gungeon-style pillar cover & twin ledges
                fill(&mut tiles, 8, 12, 9, 14, RoomTile::Solid);
                fill(&mut tiles, 20, 12, 21, 14, RoomTile::Solid);
                fill(&mut tiles, 7, 10, 11, 10, RoomTile::Platform);
                fill(&mut tiles, 18, 10, 22, 10, RoomTile::Platform);
                spawns.push(EnemySpawn { kind: EnemyKind::HardHat, x: 190.0, y: 240.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::Gargoyle, x: 318.0, y: 10.0 * 16.0, is_elite: false });
                spawns.push(EnemySpawn { kind: EnemyKind::FlutterWisp, x: 240.0, y: 76.0, is_elite: false });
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
                // Spire Ascent: Final Save Shrine + optional Prism Split upgrade before the Sovereign!
                shrine = Some((196.0, 240.0));
                fill(&mut tiles, 4, 11, 9, 11, RoomTile::Platform);
                fill(&mut tiles, 20, 11, 25, 11, RoomTile::Platform);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(ItemId::PrismSplit),
                    x: 364.0,
                    y: 11.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                torches = vec![(80, 108), (160, 160), (320, 160), (400, 108)];
                urns.clear();
            }
            _ => {
                // Solar Sanctum (0, -3): TRUE FINAL BOSS — SOLAR SOVEREIGN!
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
        carve_doors(&mut tiles, door_l, door_r, door_u, door_d);

        let cleared = spawns.is_empty();
        rooms.push(WorldRoom {
            id,
            name: sp.name,
            biome: sp.biome,
            gx: sp.gx,
            gy: sp.gy,
            kind: sp.kind,
            tiles,
            door_l,
            door_r,
            door_u,
            door_d,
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
