pub mod apu;
pub mod art;
pub mod audio;
pub mod font;
pub mod game;
pub mod gfx;
pub mod items;
pub mod render;
pub mod rooms;
pub mod save;
pub mod sprites;
pub mod traits;
pub mod types;
pub mod world;

pub use audio::{ChiptuneEngine, Sfx};
pub use font::{SCREEN_H, SCREEN_W};
pub use game::AmberGame;
pub use items::{ItemId, Stats};
pub use rooms::{floor_biome, Biome, PedestalKind, RoomKind};
pub use save::MetaSave;
pub use traits::{btn, InputState};
pub use types::{Mode, SlashDir};
pub use world::{build_world, DoorSide, GateKind, WorldRoom};

#[cfg(test)]
mod tests {
    use super::*;
    use rooms::RoomTile;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn world_has_22_reciprocally_connected_rooms_and_clear_doors() {
        let rooms = build_world();
        assert_eq!(rooms.len(), 22);

        let find = |x: i32, y: i32| rooms.iter().find(|r| r.gx == x && r.gy == y);
        for r in &rooms {
            // Every declared door must have a reciprocal door in the target room
            for (has_d, dx, dy, side) in [
                (r.door_l, -1, 0, DoorSide::Left),
                (r.door_r, 1, 0, DoorSide::Right),
                (r.door_u, 0, -1, DoorSide::Up),
                (r.door_d, 0, 1, DoorSide::Down),
            ] {
                if !has_d { continue; }
                let nbr = find(r.gx + dx, r.gy + dy).expect("door points to missing room");
                let back = match side {
                    DoorSide::Left => nbr.door_r,
                    DoorSide::Right => nbr.door_l,
                    DoorSide::Up => nbr.door_d,
                    DoorSide::Down => nbr.door_u,
                };
                assert!(back, "{} {:?} -> {} is not reciprocal!", r.name, side, nbr.name);

                // STRICT: NO accidental un-gated cross-biome leaks anywhere in the world!
                if r.biome != nbr.biome {
                    let opp = match side {
                        DoorSide::Left => DoorSide::Right,
                        DoorSide::Right => DoorSide::Left,
                        DoorSide::Up => DoorSide::Down,
                        DoorSide::Down => DoorSide::Up,
                    };
                    let gated_here = r.gates.iter().any(|g| g.side == side);
                    let gated_there = nbr.gates.iter().any(|g| g.side == opp);
                    assert!(
                        gated_here || gated_there,
                        "UNGATED CROSS-BIOME LEAK: {} (b{}) {:?} <-> {} (b{})",
                        r.name, r.biome, side, nbr.name, nbr.biome
                    );
                }
            }

            // Specifically assert East Cloister (1,0) does NOT leak down into Clockwork Vault!
            if r.name == "EAST CLOISTER" {
                assert!(!r.door_d, "East Cloister must NEVER open down into Dynamo Vault!");
            }

            if r.door_d {
                for x in r.door_d_col..=(r.door_d_col + 3) {
                    assert_eq!(r.tiles[(r.h - 2) * r.w + x], RoomTile::Platform, "{} door_d grate", r.name);
                    assert_eq!(r.tiles[(r.h - 1) * r.w + x], RoomTile::Air, "{} door_d open", r.name);
                }
            }
            if r.door_u {
                for x in r.door_u_col..=(r.door_u_col + 3) {
                    assert_eq!(r.tiles[x], RoomTile::Air, "{} door_u y=0", r.name);
                    assert_eq!(r.tiles[r.w + x], RoomTile::Air, "{} door_u y=1", r.name);
                }
            }
            if r.door_l {
                for y in r.door_l_row..=(r.door_l_row + 3) {
                    assert_eq!(r.tiles[y * r.w], RoomTile::Air, "{} door_l", r.name);
                }
            }
            if r.door_r {
                for y in r.door_r_row..=(r.door_r_row + 3) {
                    assert_eq!(r.tiles[y * r.w + (r.w - 1)], RoomTile::Air, "{} door_r", r.name);
                }
            }
        }

        // BFS from Citadel Gate (0,0) must reach ALL 22 rooms!
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        q.push_back((0, 0));
        seen.insert((0, 0));
        while let Some((x, y)) = q.pop_front() {
            let r = find(x, y).unwrap();
            for (ok, nx, ny) in [
                (r.door_l, x - 1, y),
                (r.door_r, x + 1, y),
                (r.door_u, x, y - 1),
                (r.door_d, x, y + 1),
            ] {
                if ok && seen.insert((nx, ny)) {
                    q.push_back((nx, ny));
                }
            }
        }
        assert_eq!(seen.len(), 22, "All 22 rooms must be reachable in the world graph!");
    }

    #[test]
    fn sequential_boss_boon_chain_unlocks_next_biome() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);

        // 1. Citadel Gate (0,0) has locked Frost Gate on LEFT & Solar Gate on DOWN!
        assert_eq!(g.world.cur_room, 0);
        assert_eq!(g.world.gates_open, 0);

        // Wrong element must NOT open Citadel Frost Gate
        g.world.projectiles.push(types::Projectile {
            x: 18.0, y: 208.0, vx: -5.0, vy: 0.0, damage: 1, size: 4, color: 0xFFB042,
            friendly: true, bounces: 0, pierce: 0, frost: false, spark: false,
            charged: false, life: 20, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert_eq!(g.world.gates_open & 1, 0);

        // 2. Defeat Boss 1 (Citadel Keep — Iron Sentinel) -> grants FROST PRISM!
        let keep = g.world.rooms.iter().position(|r| r.name == "CITADEL KEEP").unwrap();
        g.world.cur_room = keep;
        g.world.rooms[keep].cleared = false;
        g.world.boss_intro = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.items.contains(&ItemId::FrostPrism), "Boss 1 must reward FROST PRISM!");
        assert!(g.world.bosses_defeated & 1 != 0);

        // 3. Defeat Boss 2 (Tide Sanctum — Tide Archon) -> grants CHAIN SPARK + Crypt Seal 1/3!
        let tide = g.world.rooms.iter().position(|r| r.name == "TIDE SANCTUM").unwrap();
        g.world.cur_room = tide;
        g.world.rooms[tide].cleared = false;
        g.world.boss_intro = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.items.contains(&ItemId::ChainSpark), "Boss 2 must reward CHAIN SPARK!");
        assert_eq!(g.world.seals_count(), 1);

        // 4. Defeat Boss 3 (Pendulum Foundry — Clockwork Sentinel) -> grants SUNFIRE CORE + Seal 2/3!
        let clock = g.world.rooms.iter().position(|r| r.name == "PENDULUM FOUNDRY").unwrap();
        g.world.cur_room = clock;
        g.world.rooms[clock].cleared = false;
        g.world.boss_intro = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.items.contains(&ItemId::SunfireCore), "Boss 3 must reward SUNFIRE CORE!");
        assert_eq!(g.world.seals_count(), 2);

        // 5. Defeat Boss 4 (Cinder Throne — Cinder Archon) -> grants PRISM SPLIT + Seal 3/3 (opens Grand Nave)!
        let cinder = g.world.rooms.iter().position(|r| r.name == "CINDER THRONE").unwrap();
        g.world.cur_room = cinder;
        g.world.rooms[cinder].cleared = false;
        g.world.boss_intro = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.items.contains(&ItemId::PrismSplit), "Boss 4 must reward PRISM SPLIT!");
        assert_eq!(g.world.seals_count(), 3);

        // Grand Nave 3-Seal Gate now opens cleanly into Solar Spire!
        let nave = g.world.rooms.iter().position(|r| r.name == "GRAND NAVE").unwrap();
        g.world.cur_room = nave;
        g.world.room_grace = 0;
        g.world.px = 240.0;
        g.world.py = 20.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "SPIRE ASCENT");
    }

    #[test]
    fn save_shrine_persists_progress_and_death_respawns_at_shrine() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.grant_item(ItemId::WindBoots);
        g.world.hp = 1;

        g.world.px = 148.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false, false);
        assert_eq!(g.world.hp, g.world.stats.max_hp);
        let enc = g.export_meta();

        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert_eq!(g2.world.items, vec![ItemId::WindBoots]);
        assert_eq!(g2.world.shrine_room, 0);

        // Death respawns cleanly at Shrine keeping relics!
        g2.world.mode = Mode::Dead;
        g2.world.prev_a = false;
        let _ = g2.step_frame(InputState { p1: btn::A, p2: 0 }, false, false, false);
        assert_eq!(g2.world.mode, Mode::Playing);
        assert_eq!(g2.world.cur_room, g2.world.shrine_room);
        assert_eq!(g2.world.items, vec![ItemId::WindBoots]);
    }

    #[test]
    fn open_normal_doors_scrolling_camera_pause_menu_and_biome_card() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        assert_eq!(g.world.biome_card.map(|(b, _)| b), Some(1));

        // Enter wide 60x17 East Cloister -> verify camera scrolls & living enemies don't trap you!
        let east = g.world.rooms.iter().position(|r| r.name == "EAST CLOISTER").unwrap();
        assert_eq!(g.world.rooms[east].w, 60);
        g.world.cur_room = east;
        g.world.rooms[east].cleared = false;
        g.world.room_grace = 0;
        g.world.px = 640.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.cam_x > 0.0);

        g.world.px = 2.0;
        let _ = g.step_frame(InputState { p1: btn::LEFT, p2: 0 }, false, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "CITADEL GATE");
        for _ in 0..14 { let _ = g.step_frame(InputState::default(), false, false, false); }

        // START opens Pause Menu -> DOWN twice -> RELICS & STATS -> SELECT -> World Map
        g.world.prev_start = false;
        let _ = g.step_frame(InputState { p1: btn::START, p2: 0 }, false, false, false);
        assert_eq!(g.world.mode, Mode::PauseMenu);
        let _ = g.step_frame(InputState::default(), false, false, false);
        let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, false);
        let _ = g.step_frame(InputState::default(), false, false, false);
        let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, false);
        let _ = g.step_frame(InputState::default(), false, false, false);
        let _ = g.step_frame(InputState { p1: btn::START, p2: 0 }, false, false, false);
        assert_eq!(g.world.mode, Mode::StatsView);
        let _ = g.step_frame(InputState::default(), false, false, false);
        let _ = g.step_frame(InputState { p1: btn::SELECT, p2: 0 }, false, false, false);
        assert_eq!(g.world.mode, Mode::Paused);

        // Entering Flooded Descent (Sunken Crypt) triggers Biome 2 Discovery Card & persists!
        g.world.mode = Mode::Playing;
        g.world.biome_card = None;
        g.world.cur_room = 0;
        g.world.gates_open = 1; // Frost Gate opened
        g.world.room_grace = 0;
        g.world.px = 2.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::LEFT, p2: 0 }, false, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "FLOODED DESCENT");
        assert_eq!(g.world.biome_card.map(|(b, _)| b), Some(2));
        let enc = g.export_meta();
        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        assert_ne!(g2.meta.biomes_discovered & (1 << 1), 0);

        // Title Screen EXIT option sets should_quit = true!
        let mut g3 = AmberGame::new(48_000, 0);
        assert!(!g3.should_quit);
        let _ = g3.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, false);
        let _ = g3.step_frame(InputState::default(), false, false, false);
        let _ = g3.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, false);
        let _ = g3.step_frame(InputState::default(), false, false, false);
        let _ = g3.step_frame(InputState { p1: btn::START, p2: 0 }, false, false, false);
        assert!(g3.should_quit, "Selecting EXIT on Title Screen must set should_quit!");

        // HardHat on elevated platform in East Cloister must NEVER walk off & fly!
        let mut g4 = AmberGame::new(48_000, 0);
        g4.restart(0, true);
        let east = g4.world.rooms.iter().position(|r| r.name == "EAST CLOISTER").unwrap();
        g4.world.cur_room = east;
        g4.world.rooms[east].cleared = false;
        g4.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::HardHat,
            x: 464.0, y: 160.0, vx: 0.0, vy: 0.0, hp: 6, max_hp: 6,
            alive: true, timer: 50, is_elite: false,
            shielded: false, telegraph: false, chill: 0, hurt_flash: 0,
        }];
        g4.world.px = 200.0;
        g4.world.py = 240.0;
        g4.world.cam_x = 200.0;
        for _ in 0..90 {
            let _ = g4.step_frame(InputState::default(), false, false, false);
        }
        let hh = &g4.world.enemies[0];
        assert!(hh.x >= 400.0 && hh.x <= 528.0, "HardHat walked off platform to x={}", hh.x);
        assert!((hh.y - 160.0).abs() < 1.0, "HardHat floated to y={}", hh.y);
    }

    #[test]
    fn staff_slash_pogo_cuts_bullets_and_builds_nova_soul() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.px = 220.0;
        g.world.py = 180.0;
        g.world.on_ground = false;
        g.world.vy = 2.0;
        g.world.air_jumps_left = 0;
        g.world.spell_charges = 0;
        g.world.nova_soul = 0;
        g.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::HopSlime,
            x: 220.0, y: 204.0, vx: 0.0, vy: 0.0, hp: 10, max_hp: 10,
            alive: true, timer: 10, is_elite: false,
            shielded: false, telegraph: false, chill: 0, hurt_flash: 0,
        }];
        g.world.projectiles = vec![types::Projectile {
            x: 220.0, y: 196.0, vx: -1.0, vy: 0.0, damage: 1, size: 4, color: 0xFF5577,
            friendly: false, bounces: 0, pierce: 0, frost: false, spark: false,
            charged: false, life: 60, hit_ids: Vec::new(),
        }];

        // Downward slash pogo-bounces off Slime, cuts incoming bullet, and builds nova_soul!
        let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, true);
        assert!(g.world.vy < -5.0, "Downward slash must pogo bounce, got vy={}", g.world.vy);
        assert!(g.world.enemies[0].hp < 10, "Slash must damage enemy!");
        assert!(g.world.projectiles.is_empty(), "Slash must cut incoming enemy bullet!");
        assert!(g.world.nova_soul >= 2, "Slash hit + bullet cut must charge nova_soul, got {}", g.world.nova_soul);
    }

    #[test]
    fn merchant_purchase_and_mv2_save_round_trip() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.gold = 35;
        // Buy one-time VitalChalice (28G, shop_bit 0) in CITADEL GATE at (410, 240)
        g.world.px = 410.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false, false);
        assert_eq!(g.world.gold, 7);
        assert!(g.world.items.contains(&ItemId::VitalChalice));
        assert_ne!(g.world.shop_bought & 1, 0);

        let enc = g.export_meta();
        assert!(enc.starts_with("mv2,"));
        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert_eq!(g2.world.shop_bought & 1, 1);
        assert!(g2.world.items.contains(&ItemId::VitalChalice));
        let chalice = g2.world.rooms[0].pedestals.iter().find(|p| p.shop_bit == Some(0)).unwrap();
        assert!(chalice.taken, "Purchased shop relic must stay taken after reload!");
    }

    #[test]
    fn bench_style_respawn_keeps_cleared_room_until_shrine_rest() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        let east = g.world.rooms.iter().position(|r| r.name == "EAST CLOISTER").unwrap();
        g.world.cur_room = east;
        g.world.rooms[east].cleared = true;
        g.world.enemies.clear();

        // Leave and re-enter East Cloister -> stays cleared!
        g.world.room_grace = 0;
        g.world.px = 2.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::LEFT, p2: 0 }, false, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "CITADEL GATE");
        for _ in 0..14 { let _ = g.step_frame(InputState::default(), false, false, false); }
        g.world.room_grace = 0;
        g.world.px = 478.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, false, false);
        for _ in 0..14 { let _ = g.step_frame(InputState::default(), false, false, false); }
        assert_eq!(g.world.rooms[g.world.cur_room].name, "EAST CLOISTER");
        assert!(g.world.rooms[east].cleared, "Cleared normal room must stay cleared before shrine rest!");

        // Return to Shrine in Citadel Gate and rest -> regular rooms respawn!
        g.world.cur_room = 0;
        g.world.px = 148.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false, false);
        assert!(!g.world.rooms[east].cleared, "Resting at Shrine must respawn regular rooms!");
    }
}
