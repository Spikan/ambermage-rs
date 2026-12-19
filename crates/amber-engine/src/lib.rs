pub mod apu;
pub mod art;
pub mod audio;
pub mod font;
pub mod game;
pub mod items;
pub mod rooms;
pub mod sprites;
pub mod traits;
pub mod world;

pub use audio::{ChiptuneEngine, Sfx};
pub use font::{SCREEN_H, SCREEN_W};
pub use game::{AmberGame, MageClass, MetaSave, Mode};
pub use items::{ItemId, Stats, Synergy};
pub use rooms::{floor_biome, Biome, PedestalKind, RoomKind};
pub use traits::{btn, InputState};
pub use world::{build_world, DoorSide, GateKind, WorldRoom};

#[cfg(test)]
mod tests {
    use super::*;
    use rooms::RoomTile;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn world_has_23_reciprocally_connected_rooms_and_clear_doors() {
        let rooms = build_world();
        assert_eq!(rooms.len(), 23);

        // Verify reciprocal doorway links & unobstructed door shafts
        let find = |x: i32, y: i32| rooms.iter().find(|r| r.gx == x && r.gy == y);
        for r in &rooms {
            assert_eq!(r.door_l, find(r.gx - 1, r.gy).is_some(), "{} door_l mismatch", r.name);
            assert_eq!(r.door_r, find(r.gx + 1, r.gy).is_some(), "{} door_r mismatch", r.name);
            assert_eq!(r.door_u, find(r.gx, r.gy - 1).is_some(), "{} door_u mismatch", r.name);
            assert_eq!(r.door_d, find(r.gx, r.gy + 1).is_some(), "{} door_d mismatch", r.name);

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

        // BFS from Citadel Gate (0,0) must reach ALL 19 rooms!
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
        assert_eq!(seen.len(), 23, "All 23 rooms must be reachable in the world graph!");
    }

    #[test]
    fn ability_gates_require_matching_elements_and_three_seals_open_spire() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);

        // Move to Cistern Crossing (-2, 1) which has a Frost Gate on Down
        let cistern = g.world.rooms.iter().position(|r| r.name == "CISTERN CROSSING").unwrap();
        g.world.cur_room = cistern;
        g.world.rooms[cistern].cleared = true;
        assert_eq!(g.world.gates_open, 0);

        // Wrong element (plain shot) must NOT open Frost Gate
        g.world.projectiles.push(game::Projectile {
            x: 240.0, y: 238.0, vx: 0.0, vy: 5.0, damage: 1, size: 4, color: 0xFFB042,
            friendly: true, bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
            cluster: 0, homing: 0, charged: false, life: 20, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.gates_open & 1, 0, "Plain bolt must NOT open Frost Gate!");

        // Frost shot MUST permanently open Frost Gate (flag_id 0)!
        g.world.projectiles.push(game::Projectile {
            x: 240.0, y: 238.0, vx: 0.0, vy: 5.0, damage: 1, size: 4, color: 0x6CE4FF,
            friendly: true, bounces: 0, pierce: 0, sawblade: false, frost: true, spark: false,
            cluster: 0, homing: 0, charged: false, life: 20, hit_ids: Vec::new(),
        });
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.gates_open & 1, 1, "Frost bolt must shatter Frost Gate!");

        // Grand Nave 3-Seal Gate opens automatically when all 3 seals are lit!
        let nave = g.world.rooms.iter().position(|r| r.name == "GRAND NAVE").unwrap();
        g.world.cur_room = nave;
        assert_eq!(g.world.seals_count(), 0);
        g.world.seals = 0b111;
        assert_eq!(g.world.seals_count(), 3);
        // Up doorway tile must now be Air!
        g.world.px = 240.0;
        g.world.py = 40.0;
        g.world.room_grace = 0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        g.world.py = 20.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "SPIRE ASCENT");
    }

    #[test]
    fn save_shrine_persists_progress_and_death_respawns_at_shrine() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.grant_item(ItemId::WindBoots);
        g.world.hp = 1;

        // Activate Citadel Gate Shrine with UP
        g.world.px = 240.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        assert_eq!(g.world.hp, g.world.stats.max_hp, "Shrine must heal player to full!");
        let enc = g.export_meta();

        // Reload into a brand-new game instance
        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert_eq!(g2.world.items, vec![ItemId::WindBoots]);
        assert_eq!(g2.world.shrine_room, 0);

        // Toggle Pause Map cleanly with SELECT
        let _ = g2.step_frame(InputState { p1: btn::SELECT, p2: 0 }, false, false);
        assert_eq!(g2.world.mode, Mode::Paused);
        let _ = g2.step_frame(InputState::default(), false, false);
        let _ = g2.step_frame(InputState { p1: btn::SELECT, p2: 0 }, false, false);
        assert_eq!(g2.world.mode, Mode::Playing);

        // Death respawns cleanly at Shrine keeping relics!
        g2.world.mode = Mode::Dead;
        g2.world.prev_a = false;
        let _ = g2.step_frame(InputState { p1: btn::A, p2: 0 }, false, false);
        assert_eq!(g2.world.mode, Mode::Playing);
        assert_eq!(g2.world.cur_room, g2.world.shrine_room);
        assert_eq!(g2.world.items, vec![ItemId::WindBoots]);
    }

    #[test]
    fn normal_rooms_stay_open_with_enemies_and_start_opens_pause_menu() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);

        // Move into wide 60x17 West Cloister (960px wide!) and verify camera scrolls smoothly!
        let west = g.world.rooms.iter().position(|r| r.name == "WEST CLOISTER").unwrap();
        assert_eq!(g.world.rooms[west].w, 60);
        g.world.cur_room = west;
        g.world.rooms[west].cleared = false;
        g.world.room_grace = 0;
        g.world.px = 760.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(g.world.cam_x > 0.0, "Camera must scroll smoothly inside wide 60x17 hall!");

        g.world.px = 958.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "CITADEL GATE", "Normal rooms must let players leave past living enemies!");
        for _ in 0..14 { let _ = g.step_frame(InputState::default(), false, false); }

        // Boss rooms MUST remain sealed while boss is alive
        let boss = g.world.rooms.iter().position(|r| r.name == "TIDE SANCTUM").unwrap();
        g.world.cur_room = boss;
        g.world.rooms[boss].cleared = false;
        g.world.boss_intro = 0;
        g.world.room_grace = 0;
        g.world.px = 240.0;
        g.world.py = 18.0;
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "TIDE SANCTUM", "Boss arena must stay sealed until defeated!");

        // START opens Pause Menu -> DOWN twice -> RELICS & STATS -> START back -> SELECT to Map
        g.world.prev_start = false;
        let _ = g.step_frame(InputState { p1: btn::START, p2: 0 }, false, false);
        assert_eq!(g.world.mode, Mode::PauseMenu);
        let _ = g.step_frame(InputState::default(), false, false);
        let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false);
        let _ = g.step_frame(InputState::default(), false, false);
        let _ = g.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false);
        let _ = g.step_frame(InputState::default(), false, false);
        let _ = g.step_frame(InputState { p1: btn::START, p2: 0 }, false, false);
        assert_eq!(g.world.mode, Mode::StatsView);
        let _ = g.step_frame(InputState::default(), false, false);
        let _ = g.step_frame(InputState { p1: btn::SELECT, p2: 0 }, false, false);
        assert_eq!(g.world.mode, Mode::Paused);
    }

    #[test]
    fn biome_discovery_card_triggers_once_per_biome_and_persists() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        assert_eq!(g.world.biome_card.map(|(b, _)| b), Some(1));

        // Step into Sunken Crypt (Flooded Descent) -> fires Biome 2 card!
        g.world.biome_card = None;
        let crypt = g.world.rooms.iter().position(|r| r.name == "FLOODED DESCENT").unwrap();
        g.world.cur_room = crypt;
        g.world.px = 450.0;
        g.world.py = 240.0;
        g.world.room_grace = 0;
        let _ = g.step_frame(InputState::default(), false, false);
        let west = g.world.rooms.iter().position(|r| r.name == "WEST CLOISTER").unwrap();
        g.world.cur_room = west;
        g.world.px = 2.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::LEFT, p2: 0 }, false, false);
        assert_eq!(g.world.rooms[g.world.cur_room].name, "FLOODED DESCENT");
        assert_eq!(g.world.biome_card.map(|(b, _)| b), Some(2), "First entry to Sunken Crypt must show discovery card!");

        // Persist & reload -> Sunken Crypt already discovered, no duplicate popup!
        let enc = g.export_meta();
        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert_ne!(g2.world.biomes_discovered & (1 << 1), 0);
    }
}
