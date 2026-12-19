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
    /// Floor 1 boss: hopping cannon colossus with clear crouch/flash telegraphs
    IronSentinel,
    /// Floor 2+ boss: levitating arcane sovereign firing spiral rings & spreads
    PyroArchon,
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
    let target = (8 + (floor as usize).min(2)).min(10);
    let mut coords: Vec<(i32, i32)> = vec![(0, 0)];
    let dirs = [(1, 0), (-1, 0), (0, -1), (0, 1)];

    let mut guard = 0;
    while coords.len() < target && guard < 250 {
        guard += 1;
        let base = coords[rng.range(coords.len())];
        let (dx, dy) = dirs[rng.range(4)];
        let nc = (base.0 + dx, base.1 + dy);
        if nc.0.abs() > 3 || nc.1.abs() > 2 || coords.contains(&nc) {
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

    let shop_idx = special_candidates.first().copied();
    let mut treasure_idxs = Vec::new();
    for &ci in special_candidates.iter().skip(1) {
        if treasure_idxs.len() < 2 {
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

        let tiles = build_room_tiles(kind, door_l, door_r, door_u, door_d, rng.range(3));
        let mut spawns = Vec::new();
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
                // Balanced per-floor pricing so shops feel like a real risk-reward decision!
                let f = (floor as u32).saturating_sub(1);
                pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(pick_item(rng)),
                    x: 132.0,
                    y: 15.0 * 16.0,
                    price: 15 + f * 4,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::SoulOrb,
                    x: 240.0,
                    y: 15.0 * 16.0,
                    price: 8 + f * 2,
                    taken: false,
                });
                pedestals.push(Pedestal {
                    kind: PedestalKind::HeartPotion,
                    x: 348.0,
                    y: 15.0 * 16.0,
                    price: 6 + f,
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
                } else {
                    let count = (3 + (floor as usize) + rng.range(2)).min(7);
                    let choices = [
                        EnemyKind::HardHat,
                        EnemyKind::Gargoyle,
                        EnemyKind::FlutterWisp,
                        EnemyKind::HopSlime,
                    ];
                    let xs = [108.0, 165.0, 315.0, 372.0, 136.0, 344.0, 240.0];
                    let elite_chance = if floor <= 1 { 0 } else { (18 + floor as usize * 12).min(60) };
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
                }
                combat_order += 1;

                for &ux in &[68.0, 412.0] {
                    if rng.range(100) < 75 {
                        urns.push(Urn { x: ux, y: 15.0 * 16.0, broken: false });
                    }
                }
            }
            RoomKind::Boss => {
                let boss_kind = if floor % 2 == 1 {
                    EnemyKind::IronSentinel
                } else {
                    EnemyKind::PyroArchon
                };
                let by = if boss_kind == EnemyKind::PyroArchon { 120.0 } else { 15.0 * 16.0 };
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
            pedestals,
            urns,
            floor_portal: false,
        });
    }

    rooms
}

fn build_room_tiles(
    kind: RoomKind,
    door_l: bool,
    door_r: bool,
    door_u: bool,
    door_d: bool,
    variant: usize,
) -> Vec<RoomTile> {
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
        RoomKind::Combat => match variant {
            0 => {
                for x in 5..=9 { set(x, 12, RoomTile::Platform); }
                for x in 20..=24 { set(x, 12, RoomTile::Platform); }
                for x in 12..=17 { set(x, 9, RoomTile::Platform); }
                // Place spikes away from center bottom door shaft (12..=17)!
                set(7, 14, RoomTile::Spike);
                set(8, 14, RoomTile::Spike);
                set(21, 14, RoomTile::Spike);
                set(22, 14, RoomTile::Spike);
            }
            1 => {
                for x in 6..=10 { set(x, 11, RoomTile::Platform); }
                for x in 19..=23 { set(x, 11, RoomTile::Platform); }
                // Low flanking cover blocks (NEVER block center doors x=12..=17!)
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
