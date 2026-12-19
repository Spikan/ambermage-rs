//! Seeded roguelike floor generator (Binding of Isaac grid layout) with crisp
//! 1-screen Mega Man-style arenas (30x17 tiles = 480x270), guaranteed clear doors,
//! Treasure rooms, a Merchant Shop room, and the Iron Sentinel Boss room.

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

pub fn floor_biome(floor: u32) -> Biome {
    match ((floor.saturating_sub(1)) % 5) as u8 {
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
    /// Metool homage: walks, briefly ducks in shell deflecting weak hits, pops up & telegraphs!
    HardHat,
    /// Grounded stone turret with bright eye telegraph before shooting
    Gargoyle,
    /// Floating arcane wisp drifting on a readable sine path
    FlutterWisp,
    /// Bouncing slime jumper with crouch telegraph
    HopSlime,
    /// Floor 1/3 boss: hopping cannon colossus (bronze Clockwork variant on Floor 3!)
    IronSentinel,
    /// Floor 2/4 boss: levitating arcane sovereign firing spiral rings
    PyroArchon,
    /// Floor 5 True Final Boss: SOLAR SOVEREIGN!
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
    HeartPotion, // heals +4 HP (sold in Shop!)
    SoulOrb,     // +2 temporary Arcane Shield Hearts (sold in Shop!)
    AltarDeal(ItemId), // Sun Altar deal: trade 2 max/current HP for a Relic!
}

#[derive(Debug, Clone)]
pub struct Pedestal {
    pub kind: PedestalKind,
    pub x: f32,
    pub y: f32,
    pub price: u32, // 0 = free (Starter/Treasure/Boss drop), >0 = Shop!
    pub taken: bool,
}

#[derive(Debug, Clone)]
pub struct Urn {
    pub x: f32,
    pub y: f32,
    pub broken: bool,
}

#[derive(Debug, Clone)]
pub struct RoomData {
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
    pub wave2_spawns: Vec<EnemySpawn>,
    pub pedestals: Vec<Pedestal>,
    pub urns: Vec<Urn>,
    pub floor_portal: bool,
}

/// Deterministic xorshift64 PRNG so runs are reproducible and shareable.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn range(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() as usize) % n }
    }
}

pub fn generate_floor(floor: u32, _seed: u64, rng: &mut Rng) -> Vec<RoomData> {
    // Richer Isaac-style floor size: 11 rooms on Floor 1 scaling up to 14 rooms on Floors 4-5!
    let target = (10 + (floor as usize).min(4)).min(14);
    let mut coords: Vec<(i32, i32)> = vec![(0, 0)];
    let dirs = [(1, 0), (-1, 0), (0, -1), (0, 1)];

    let mut guard = 0;
    while coords.len() < target && guard < 360 {
        guard += 1;
        let base = coords[rng.range(coords.len())];
        let (dx, dy) = dirs[rng.range(4)];
        let nc = (base.0 + dx, base.1 + dy);
        if nc.0.abs() > 3 || nc.1.abs() > 3 || coords.contains(&nc) {
            continue;
        }
        let adj = dirs.iter().filter(|&&(ax, ay)| coords.contains(&(nc.0 + ax, nc.1 + ay))).count();
        if adj <= 2 {
            coords.push(nc);
        }
    }

    // Pick Boss room farthest from (0,0)
    let boss_idx = coords
        .iter()
        .enumerate()
        .skip(1)
        .max_by_key(|&(_, &(x, y))| x.abs() + y.abs())
        .map(|(i, _)| i)
        .unwrap_or(1.min(coords.len() - 1));

    // Prefer leaf rooms for Shop + 2 Treasure rooms
    let mut special_candidates: Vec<usize> = (1..coords.len())
        .filter(|&i| {
            i != boss_idx
                && dirs
                    .iter()
                    .filter(|&&(dx, dy)| coords.contains(&(coords[i].0 + dx, coords[i].1 + dy)))
                    .count()
                    == 1
        })
        .collect();
    for i in 1..coords.len() {
        if i != boss_idx && !special_candidates.contains(&i) {
            special_candidates.push(i);
        }
    }

    // Classic Isaac economy: 1 Shop + 1 Treasure room per floor (so every relic feels earned!)
    let shop_idx = special_candidates.first().copied();
    let mut treasure_idxs = Vec::new();
    for &ci in special_candidates.iter().skip(1) {
        if treasure_idxs.is_empty() {
            treasure_idxs.push(ci);
        }
    }

    // Rarity-weighted, no-repeat pool across the 28 relics!
    let mut drawn = Vec::new();
    let mut pick_item = |rng: &mut Rng| -> ItemId {
        for _ in 0..40 {
            let roll = rng.range(100);
            let want = if roll < 52 {
                crate::items::Rarity::Common
            } else if roll < 88 {
                crate::items::Rarity::Rare
            } else {
                crate::items::Rarity::Mythic
            };
            let candidates: Vec<ItemId> = ItemId::ALL
                .iter()
                .copied()
                .filter(|it| it.rarity() == want && !drawn.contains(it))
                .collect();
            if !candidates.is_empty() {
                let it = candidates[rng.range(candidates.len())];
                drawn.push(it);
                return it;
            }
        }
        let it = ItemId::ALL[rng.range(ItemId::ALL.len())];
        drawn.push(it);
        it
    };

    let mut combat_order = 0usize;
    let mut rooms = Vec::with_capacity(coords.len());
    for (i, &(gx, gy)) in coords.iter().enumerate() {
        let door_l = coords.contains(&(gx - 1, gy));
        let door_r = coords.contains(&(gx + 1, gy));
        let door_u = coords.contains(&(gx, gy - 1));
        let door_d = coords.contains(&(gx, gy + 1));

        let kind = if i == 0 {
            RoomKind::Start
        } else if i == boss_idx {
            RoomKind::Boss
        } else if shop_idx == Some(i) {
            RoomKind::Shop
        } else if treasure_idxs.contains(&i) {
            RoomKind::Treasure
        } else {
            RoomKind::Combat
        };

        let tiles = build_room_tiles(floor, kind, door_l, door_r, door_u, door_d, rng.range(3));
        let mut spawns = Vec::new();
        let mut wave2_spawns = Vec::new();
        let mut pedestals = Vec::new();
        let mut urns = Vec::new();

        match kind {
            RoomKind::Start => {
                if floor == 1 {
                    pedestals.push(Pedestal {
                        kind: PedestalKind::Relic(pick_item(rng)),
                        x: 240.0,
                        y: 15.0 * 16.0,
                        price: 0,
                        taken: false,
                    });
                }
                urns.push(Urn { x: 64.0, y: 15.0 * 16.0, broken: false });
                urns.push(Urn { x: 416.0, y: 15.0 * 16.0, broken: false });
            }
            RoomKind::Treasure => {
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(pick_item(rng)),
                    x: 180.0,
                    y: 15.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(pick_item(rng)),
                    x: 300.0,
                    y: 15.0 * 16.0,
                    price: 0,
                    taken: false,
                });
            }
            RoomKind::Shop => {
                // Tight risk-reward Shop pricing so coins are meaningful choices every floor!
                let f = floor.saturating_sub(1);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(pick_item(rng)),
                    x: 132.0,
                    y: 15.0 * 16.0,
                    price: 18 + f * 5,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::SoulOrb,
                    x: 240.0,
                    y: 15.0 * 16.0,
                    price: 10 + f * 3,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::HeartPotion,
                    x: 348.0,
                    y: 15.0 * 16.0,
                    price: 8 + f * 2,
                    taken: false,
                });
            }
            RoomKind::Combat => {
                // Curated Floor-1 onboarding: teach ONE enemy mechanic at a time before mixing!
                if floor == 1 && combat_order < 4 {
                    let lineup: Vec<(EnemyKind, f32, f32)> = match combat_order {
                        0 => vec![
                            (EnemyKind::HopSlime, 160.0, 15.0 * 16.0),
                            (EnemyKind::HopSlime, 320.0, 15.0 * 16.0),
                        ],
                        1 => vec![
                            (EnemyKind::HardHat, 165.0, 15.0 * 16.0),
                            (EnemyKind::HopSlime, 330.0, 15.0 * 16.0),
                        ],
                        2 => vec![
                            (EnemyKind::Gargoyle, 130.0, 15.0 * 16.0),
                            (EnemyKind::Gargoyle, 350.0, 15.0 * 16.0),
                        ],
                        _ => vec![
                            (EnemyKind::FlutterWisp, 160.0, 108.0),
                            (EnemyKind::HopSlime, 320.0, 15.0 * 16.0),
                        ],
                    };
                    for (ek, ex, ey) in lineup {
                        spawns.push(EnemySpawn { kind: ek, x: ex, y: ey, is_elite: false });
                    }
                    // Late Floor-1 rooms introduce a crisp 2nd wave!
                    if combat_order >= 2 {
                        wave2_spawns.push(EnemySpawn {
                            kind: EnemyKind::HardHat,
                            x: 150.0,
                            y: 15.0 * 16.0,
                            is_elite: false,
                        });
                        wave2_spawns.push(EnemySpawn {
                            kind: EnemyKind::FlutterWisp,
                            x: 320.0,
                            y: 102.0,
                            is_elite: false,
                        });
                    }
                } else {
                    let count = (4 + (floor as usize) + rng.range(2)).min(8);
                    let choices = [
                        EnemyKind::HardHat,
                        EnemyKind::Gargoyle,
                        EnemyKind::FlutterWisp,
                        EnemyKind::HopSlime,
                    ];
                    let xs = [108.0, 165.0, 315.0, 372.0, 136.0, 344.0, 240.0];
                    let elite_chance = if floor <= 1 { 10 } else { (24 + floor as usize * 14).min(68) };
                    for k in 0..count {
                        let ek = choices[rng.range(choices.len())];
                        let ex = xs[(k + rng.range(xs.len())) % xs.len()];
                        let ey = match ek {
                            EnemyKind::FlutterWisp => 88.0 + (k as f32 % 3.0) * 28.0,
                            _ => 15.0 * 16.0,
                        };
                        let is_elite = rng.range(100) < elite_chance;
                        spawns.push(EnemySpawn { kind: ek, x: ex, y: ey, is_elite });
                    }
                    // Every Floor 2+ combat room spawns a real 2nd wave so rooms can't be 1-shot!
                    if floor >= 2 {
                        let w2 = (2 + (floor as usize) / 2 + rng.range(2)).min(5);
                        for k in 0..w2 {
                            let ek = choices[rng.range(choices.len())];
                            let ex = xs[(k * 2 + rng.range(xs.len())) % xs.len()];
                            let ey = match ek {
                                EnemyKind::FlutterWisp => 84.0 + (k as f32 % 3.0) * 28.0,
                                _ => 15.0 * 16.0,
                            };
                            let is_elite = rng.range(100) < elite_chance;
                            wave2_spawns.push(EnemySpawn { kind: ek, x: ex, y: ey, is_elite });
                        }
                    }
                }
                combat_order += 1;

                for &ux in &[68.0, 412.0] {
                    if rng.range(100) < 75 {
                        urns.push(Urn { x: ux, y: 15.0 * 16.0, broken: false });
                    }
                }
            }
            RoomKind::Boss => {
                let boss_kind = match (floor.saturating_sub(1)) % 5 {
                    4 => EnemyKind::SolarSovereign,
                    1 | 3 => EnemyKind::PyroArchon,
                    _ => EnemyKind::IronSentinel,
                };
                let by = match boss_kind {
                    EnemyKind::PyroArchon | EnemyKind::SolarSovereign => 114.0,
                    _ => 15.0 * 16.0,
                };
                spawns.push(EnemySpawn { kind: boss_kind, x: 340.0, y: by, is_elite: false });
            }
        }

        let cleared = matches!(kind, RoomKind::Start | RoomKind::Treasure | RoomKind::Shop);
        rooms.push(RoomData {
            gx,
            gy,
            kind,
            tiles,
            door_l,
            door_r,
            door_u,
            door_d,
            cleared,
            visited: i == 0,
            spawns,
            wave2_spawns,
            pedestals,
            urns,
            floor_portal: false,
        });
    }

    rooms
}

fn build_room_tiles(
    floor: u32,
    kind: RoomKind,
    door_l: bool,
    door_r: bool,
    door_u: bool,
    door_d: bool,
    variant: usize,
) -> Vec<RoomTile> {
    let biome_id = ((floor.saturating_sub(1)) % 5) as u8;
    let mut t = vec![RoomTile::Air; ROOM_W * ROOM_H];
    let mut set = |x: usize, y: usize, v: RoomTile| {
        if x < ROOM_W && y < ROOM_H {
            t[y * ROOM_W + x] = v;
        }
    };

    // Border walls
    for x in 0..ROOM_W {
        set(x, 0, RoomTile::Solid);
        set(x, 1, RoomTile::Solid);
        set(x, 15, RoomTile::Solid);
        set(x, 16, RoomTile::Solid);
    }
    for y in 0..ROOM_H {
        set(0, y, RoomTile::Solid);
        set(ROOM_W - 1, y, RoomTile::Solid);
    }

    // Room interior layouts FIRST (then carve guaranteed clear doorways!)
    match kind {
        RoomKind::Start => {
            for x in 5..=9 { set(x, 11, RoomTile::Platform); }
            for x in 20..=24 { set(x, 11, RoomTile::Platform); }
        }
        RoomKind::Treasure | RoomKind::Shop => {
            for x in 7..=11 { set(x, 10, RoomTile::Platform); }
            for x in 18..=22 { set(x, 10, RoomTile::Platform); }
        }
        RoomKind::Boss => {
            for x in 5..=9 { set(x, 11, RoomTile::Platform); }
            for x in 20..=24 { set(x, 11, RoomTile::Platform); }
            for x in 12..=17 { set(x, 8, RoomTile::Platform); }
        }
        RoomKind::Combat => match (biome_id, variant) {
            // Sunken Crypt (Floor 2): vertical stepping stones & deep spike trenches!
            (1, _) => {
                for x in 5..=8 { set(x, 12, RoomTile::Platform); }
                for x in 10..=12 { set(x, 9, RoomTile::Platform); }
                for x in 17..=19 { set(x, 9, RoomTile::Platform); }
                for x in 21..=24 { set(x, 12, RoomTile::Platform); }
                for x in [6usize, 7, 22, 23] { set(x, 14, RoomTile::Spike); }
            }
            // Clockwork Vault (Floor 3): Gungeon-style solid bunker cover pillars!
            (2, _) => {
                for x in 7..=8 {
                    set(x, 14, RoomTile::Solid);
                    set(x, 13, RoomTile::Solid);
                }
                for x in 21..=22 {
                    set(x, 14, RoomTile::Solid);
                    set(x, 13, RoomTile::Solid);
                }
                for x in 6..=11 { set(x, 10, RoomTile::Platform); }
                for x in 18..=23 { set(x, 10, RoomTile::Platform); }
                for x in 13..=16 { set(x, 7, RoomTile::Platform); }
            }
            // Cinder Sanctum (Floor 4): raised fire-lanes & flanking lava spikes!
            (3, _) => {
                for x in 4..=9 { set(x, 12, RoomTile::Platform); }
                for x in 11..=18 { set(x, 10, RoomTile::Platform); }
                for x in 20..=25 { set(x, 12, RoomTile::Platform); }
                for x in [5usize, 6, 7, 22, 23, 24] { set(x, 14, RoomTile::Spike); }
            }
            // Solar Spire (Floor 5): grand symmetric cathedral gauntlet!
            (4, _) => {
                for x in 4..=8 { set(x, 11, RoomTile::Platform); }
                for x in 21..=25 { set(x, 11, RoomTile::Platform); }
                for x in 11..=18 { set(x, 8, RoomTile::Platform); }
                set(10, 14, RoomTile::Solid);
                set(19, 14, RoomTile::Solid);
            }
            // Dusk Citadel (Floor 1): classic clean Mega Man platforms
            (_, 0) => {
                for x in 5..=9 { set(x, 12, RoomTile::Platform); }
                for x in 20..=24 { set(x, 12, RoomTile::Platform); }
                for x in 12..=17 { set(x, 9, RoomTile::Platform); }
                set(7, 14, RoomTile::Spike);
                set(8, 14, RoomTile::Spike);
                set(21, 14, RoomTile::Spike);
                set(22, 14, RoomTile::Spike);
            }
            (_, 1) => {
                for x in 6..=10 { set(x, 11, RoomTile::Platform); }
                for x in 19..=23 { set(x, 11, RoomTile::Platform); }
                set(9, 14, RoomTile::Solid);
                set(9, 13, RoomTile::Solid);
                set(20, 14, RoomTile::Solid);
                set(20, 13, RoomTile::Solid);
            }
            _ => {
                for x in 4..=7 { set(x, 12, RoomTile::Platform); }
                for x in 10..=19 { set(x, 10, RoomTile::Platform); }
                for x in 22..=25 { set(x, 12, RoomTile::Platform); }
                set(8, 14, RoomTile::Spike);
                set(21, 14, RoomTile::Spike);
            }
        },
    }

    // Carve GUARANTEED unobstructed doors AFTER terrain placement!
    if door_l {
        for y in 11..=14 {
            for x in 0..=3 {
                set(x, y, RoomTile::Air);
            }
        }
    }
    if door_r {
        for y in 11..=14 {
            for x in (ROOM_W - 4)..ROOM_W {
                set(x, y, RoomTile::Air);
            }
        }
    }
    if door_u {
        for x in 13..=16 {
            t[0 * ROOM_W + x] = RoomTile::Air;
            t[1 * ROOM_W + x] = RoomTile::Air;
            for y in 2..=14 {
                if t[y * ROOM_W + x] == RoomTile::Solid || t[y * ROOM_W + x] == RoomTile::Spike {
                    t[y * ROOM_W + x] = RoomTile::Air;
                }
            }
        }
        // Clean climbable stepping platforms right up to the ceiling exit
        for x in 12..=17 { t[11 * ROOM_W + x] = RoomTile::Platform; }
        for x in 12..=17 { t[7 * ROOM_W + x] = RoomTile::Platform; }
        for x in 13..=16 { t[3 * ROOM_W + x] = RoomTile::Platform; }
    }
    if door_d {
        // Completely open shaft at rows 12..=16, with a drop-through Platform grate at row 15!
        for x in 13..=16 {
            for y in 12..=14 {
                t[y * ROOM_W + x] = RoomTile::Air;
            }
            t[15 * ROOM_W + x] = RoomTile::Platform;
            t[16 * ROOM_W + x] = RoomTile::Air;
        }
    }

    t
}
