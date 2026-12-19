//! Seeded roguelike floor generator (Binding of Isaac grid layout) with crisp
//! 1-screen Mega Man-style platform arenas (30x17 tiles = 480x270).

use crate::items::ItemId;

pub const ROOM_W: usize = 30;
pub const ROOM_H: usize = 17;
pub const TILE: i32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomTile {
    Air,
    Solid,
    Platform, // one-way jump-through ledge
    Spike,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Start,
    Combat,
    Treasure,
    Boss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    /// Metool homage: walks, briefly ducks in shell deflecting normal hits, pops up & shoots!
    HardHat,
    /// Grounded stone turret shooting crisp aimed orbs
    Gargoyle,
    /// Floating arcane wisp drifting toward the mage
    FlutterWisp,
    /// Bouncing slime jumper
    HopSlime,
    /// Floor boss! Hopping cannon colossus with spread shots & charge dashes
    IronSentinel,
}

#[derive(Debug, Clone)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Pedestal {
    pub item: ItemId,
    pub x: f32,
    pub y: f32,
    pub taken: bool,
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

pub fn generate_floor(floor: u32, seed: u64, rng: &mut Rng) -> Vec<RoomData> {
    let target = (7 + (floor as usize).min(3)).min(10);
    let mut coords: Vec<(i32, i32)> = vec![(0, 0)];
    let mut _s = seed;
    let dirs = [(1, 0), (-1, 0), (0, -1), (0, 1)];

    // Walk out a connected grid of rooms
    let mut guard = 0;
    while coords.len() < target && guard < 200 {
        guard += 1;
        let base = coords[rng.range(coords.len())];
        let (dx, dy) = dirs[rng.range(4)];
        let nc = (base.0 + dx, base.1 + dy);
        if nc.0.abs() > 3 || nc.1.abs() > 2 || coords.contains(&nc) {
            continue;
        }
        // Keep layout branching like Isaac rather than a dense square
        let adj = dirs.iter().filter(|&&(ax, ay)| coords.contains(&(nc.0 + ax, nc.1 + ay))).count();
        if adj <= 2 {
            coords.push(nc);
        }
    }

    // Pick Boss room farthest from (0,0), and up to 2 Treasure rooms!
    let boss_idx = coords
        .iter()
        .enumerate()
        .skip(1)
        .max_by_key(|&(_, &(x, y))| x.abs() + y.abs())
        .map(|(i, _)| i)
        .unwrap_or(1.min(coords.len() - 1));

    let mut treasure_idxs = Vec::new();
    for i in 1..coords.len() {
        if i != boss_idx && treasure_idxs.len() < 2 {
            treasure_idxs.push(i);
        }
    }
    // Prefer leaf rooms for treasures when available
    let leaves: Vec<usize> = (1..coords.len())
        .filter(|&i| {
            i != boss_idx
                && dirs
                    .iter()
                    .filter(|&&(dx, dy)| coords.contains(&(coords[i].0 + dx, coords[i].1 + dy)))
                    .count()
                    == 1
        })
        .collect();
    if !leaves.is_empty() {
        treasure_idxs.clear();
        for &li in leaves.iter().take(2) {
            treasure_idxs.push(li);
        }
        if treasure_idxs.len() < 2 {
            for i in 1..coords.len() {
                if i != boss_idx && !treasure_idxs.contains(&i) {
                    treasure_idxs.push(i);
                    break;
                }
            }
        }
    }

    // Shuffle item pool so every run feels wildly different!
    let mut pool = ItemId::ALL.to_vec();
    for i in (1..pool.len()).rev() {
        let j = rng.range(i + 1);
        pool.swap(i, j);
    }
    let mut pool_cursor = 0usize;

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
        } else if treasure_idxs.contains(&i) {
            RoomKind::Treasure
        } else {
            RoomKind::Combat
        };

        let mut tiles = build_room_tiles(kind, door_l, door_r, door_u, door_d, rng.range(3));
        let mut spawns = Vec::new();
        let mut pedestals = Vec::new();

        match kind {
            RoomKind::Start => {
                // Gift one free starter relic on Floor 1? Even cooler: let players immediately grab a Treasure room or keep pure 1st room with a glowing pillar!
                if floor == 1 {
                    let it = pool[pool_cursor % pool.len()];
                    pool_cursor += 1;
                    pedestals.push(Pedestal { item: it, x: 240.0, y: 15.0 * 16.0, taken: false });
                }
            }
            RoomKind::Treasure => {
                // 2 glowing choice pedestals — pick 1 (Isaac style!)
                let a = pool[pool_cursor % pool.len()];
                pool_cursor += 1;
                let b = pool[pool_cursor % pool.len()];
                pool_cursor += 1;
                pedestals.push(Pedestal { item: a, x: 180.0, y: 15.0 * 16.0, taken: false });
                pedestals.push(Pedestal { item: b, x: 300.0, y: 15.0 * 16.0, taken: false });
            }
            RoomKind::Combat => {
                let count = 3 + (floor as usize).min(2) + rng.range(2);
                let choices = [
                    EnemyKind::HardHat,
                    EnemyKind::Gargoyle,
                    EnemyKind::FlutterWisp,
                    EnemyKind::HopSlime,
                ];
                let xs = [120.0, 200.0, 280.0, 360.0, 160.0, 320.0];
                for k in 0..count {
                    let ek = choices[rng.range(choices.len())];
                    let ex = xs[(k + rng.range(xs.len())) % xs.len()];
                    let ey = match ek {
                        EnemyKind::FlutterWisp => 96.0 + (k as f32 % 3.0) * 28.0,
                        _ => 15.0 * 16.0,
                    };
                    spawns.push(EnemySpawn { kind: ek, x: ex, y: ey });
                }
            }
            RoomKind::Boss => {
                // Clear floor center for fair boss duel
                for x in 3..ROOM_W - 3 {
                    tiles[14 * ROOM_W + x] = RoomTile::Air;
                }
                spawns.push(EnemySpawn {
                    kind: EnemyKind::IronSentinel,
                    x: 340.0,
                    y: 15.0 * 16.0,
                });
            }
        }

        let cleared = matches!(kind, RoomKind::Start | RoomKind::Treasure);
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

    // Carve doors cleanly
    if door_l {
        for y in 12..=14 { set(0, y, RoomTile::Air); }
    }
    if door_r {
        for y in 12..=14 { set(ROOM_W - 1, y, RoomTile::Air); }
    }
    if door_u {
        for x in 13..=16 {
            set(x, 0, RoomTile::Air);
            set(x, 1, RoomTile::Air);
        }
        // Always give stepping ledges so vertical exits are trivially reachable!
        for x in 12..=17 { set(x, 11, RoomTile::Platform); }
        for x in 12..=17 { set(x, 7, RoomTile::Platform); }
        for x in 13..=16 { set(x, 3, RoomTile::Platform); }
    }
    if door_d {
        for x in 13..=16 {
            set(x, 15, RoomTile::Platform);
            set(x, 16, RoomTile::Air);
        }
    }

    match kind {
        RoomKind::Start => {
            for x in 6..=10 { set(x, 11, RoomTile::Platform); }
            for x in 19..=23 { set(x, 11, RoomTile::Platform); }
        }
        RoomKind::Treasure => {
            for x in 9..=20 { set(x, 10, RoomTile::Platform); }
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
                set(14, 14, RoomTile::Spike);
                set(15, 14, RoomTile::Spike);
            }
            1 => {
                for x in 6..=11 { set(x, 11, RoomTile::Platform); }
                for x in 18..=23 { set(x, 11, RoomTile::Platform); }
                for x in 13..=16 { set(x, 13, RoomTile::Solid); }
                set(14, 12, RoomTile::Solid);
                set(15, 12, RoomTile::Solid);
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

    t
}
