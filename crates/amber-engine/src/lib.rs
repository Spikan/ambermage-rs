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
pub use types::{Mode, Speaker, SpikeFace};
pub use world::{build_world, DoorSide, RoomGate, WorldRoom};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn act1_world_has_25_unique_reciprocal_reachable_rooms_and_third_person_dialogue() {
        let rooms = build_world();
        assert_eq!(rooms.len(), 25, "Act 1 must have 25 handcrafted rooms!");
        let mut coords = HashSet::new();
        for r in &rooms {
            assert!(
                coords.insert((r.gx, r.gy)),
                "Duplicate grid coordinate ({}, {}) on room {}!",
                r.gx,
                r.gy,
                r.name
            );
            // Verify third-person Cube persona in all Stele dialogues (never uses first-person " I ")
            for line in &r.tablets {
                for cl in &line.cube_lines {
                    assert!(
                        !cl.contains(" I ") && !cl.starts_with("I ") && !cl.contains("I'm"),
                        "Cube dialogue must be strictly third-person: {cl}"
                    );
                }
            }
        }

        let find = |x: i32, y: i32| rooms.iter().find(|r| r.gx == x && r.gy == y);
        for r in &rooms {
            for (has_d, dx, dy, side) in [
                (r.door_l, -1, 0, DoorSide::Left),
                (r.door_r, 1, 0, DoorSide::Right),
                (r.door_u, 0, -1, DoorSide::Up),
                (r.door_d, 0, 1, DoorSide::Down),
            ] {
                if !has_d {
                    continue;
                }
                let nbr = find(r.gx + dx, r.gy + dy)
                    .unwrap_or_else(|| panic!("{} {:?} missing neighbor!", r.name, side));
                let back = match side {
                    DoorSide::Left => nbr.door_r,
                    DoorSide::Right => nbr.door_l,
                    DoorSide::Up => nbr.door_d,
                    DoorSide::Down => nbr.door_u,
                };
                assert!(back, "{} {:?} -> {} not reciprocal!", r.name, side, nbr.name);
            }
        }

        // BFS reachability from Room 0 (`FROST CAUSEWAY` at (-3, -1))
        let start = (rooms[0].gx, rooms[0].gy);
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        seen.insert(start);
        q.push_back(start);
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
        assert_eq!(seen.len(), 25, "All 25 Act 1 rooms must be connected!");
    }

    #[test]
    fn quick_tap_ice_tackle_vs_hold_bullet_time_aim_and_exact_360_preview() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;

        // 1. Quick-Tap (< 8 frames): zero aim mode, instant 1-dmg Ice Tackle!
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, true, false, false);
        assert!(!g.world.aiming && g.world.hold_charge == 1);
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, false, false);
        assert!(!g.world.aiming);
        assert!(g.world.slide_timer > 0 && !g.world.is_heavy_launch);
        assert!(g.world.vx > 5.0);

        // 2. Hold (>= 8 frames): enters 0.25x Bullet-Time Aim & matches 360° preview pixel-for-pixel!
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        g.world.px = 120.0;
        g.world.py = 200.0;
        g.world.on_ground = false;
        g.world.vy = 0.0;
        g.set_analog_aim(0.866, -0.5);
        for _ in 0..8 {
            let _ = g.step_frame(InputState::default(), true, false, false);
        }
        assert!(g.world.aiming, "Holding SLIDE >= 8 frames must enter Bullet-Time Aim!");
        let (pts, _) = g.simulate_aim_preview();

        // Release to fire heavy Aimed Launch, step 8 frames, compare against pts[3] (frame 8)!
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.is_heavy_launch);
        for _ in 0..7 {
            let _ = g.step_frame(InputState::default(), false, false, false);
        }
        let (pred_x, pred_y, _) = pts[3];
        assert!((g.world.px - pred_x).abs() < 1.5, "px={} vs pred_x={}", g.world.px, pred_x);
        assert!(
            ((g.world.py - 12.0) - pred_y).abs() < 1.5,
            "py={} vs pred_y={}",
            g.world.py - 12.0,
            pred_y
        );

        // 3. Grounded mouse-only upward dash (BOTH held release AND quick-click < 8f)
        // even if analog_aim drops to (0, 0) on the mouse-button release frame!
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        assert!(g.world.on_ground && (g.world.py - 240.0).abs() < 0.1);
        g.set_analog_aim(0.25, -0.96); // Mouse cursor above The Cube, ZERO keyboard keys pressed!
        for _ in 0..9 {
            let _ = g.step_frame(InputState::default(), true, false, false);
        }
        assert!(g.world.aiming && g.world.aim_dy < -0.9);
        // Simulate releasing Left Mouse Button (even if analog resets to 0 on release frame!)
        g.set_analog_aim(0.0, 0.0);
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(!g.world.on_ground, "Grounded mouse-only upward release must lift off ground!");
        assert!(g.world.vy < -5.0 && g.world.py < 236.0, "vy={} py={}", g.world.vy, g.world.py);

        // Also test quick-click (< 8 frames) upward from ground using only mouse!
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        g.set_analog_aim(0.0, -1.0);
        let _ = g.step_frame(InputState::default(), true, false, false);
        g.set_analog_aim(0.0, 0.0);
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(!g.world.on_ground && g.world.vy < -4.5 && g.world.py < 236.0);
    }

    #[test]
    fn shield_acolyte_frontal_block_flank_punish_and_censer_air_refresh() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;

        // Acolyte at x=240 facing LEFT (`facing_right = false`) toward The Cube at x=228: frontal block!
        g.world.px = 228.0;
        g.world.py = 240.0;
        g.world.slide_timer = 12;
        g.world.is_heavy_launch = false;
        g.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::ShieldAcolyte,
            x: 240.0,
            y: 240.0,
            vx: 0.0,
            vy: 0.0,
            hp: 4,
            max_hp: 4,
            alive: true,
            facing_right: false,
            timer: 5,
            telegraph: false,
            hurt_flash: 0,
            stagger: 0,
        }];
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert_eq!(g.world.enemies[0].hp, 4, "Shield Acolyte must block frontal tackle!");
        assert_eq!(g.world.hp, 6, "Frontal block must NOT hurt sliding Cube!");

        // Now hit from BEHIND (Cube at x=252 while Acolyte still faces left): deals full damage!
        g.world.hitstop = 0;
        g.world.px = 252.0;
        g.world.py = 240.0;
        g.world.slide_timer = 12;
        g.world.is_heavy_launch = true;
        g.world.enemy_hit_cd = 0;
        g.world.enemies[0].stagger = 0;
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert_eq!(g.world.enemies[0].hp, 2, "Flanking behind Shield Acolyte must deal 2 dmg!");

        // Bouncing off a Censer Wisp mid-air refreshes `air_launches_left = 1`!
        g.world.hitstop = 0;
        g.world.on_ground = false;
        g.world.air_launches_left = 0;
        g.world.px = 200.0;
        g.world.py = 160.0;
        g.world.slide_timer = 10;
        g.world.enemy_hit_cd = 0;
        g.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::CenserWisp,
            x: 204.0,
            y: 148.0,
            vx: 0.0,
            vy: 0.0,
            hp: 2,
            max_hp: 2,
            alive: true,
            facing_right: false,
            timer: 1,
            telegraph: false,
            hurt_flash: 0,
            stagger: 0,
        }];
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert_eq!(g.world.air_launches_left, 1, "Censer Wisp bounce must refresh mid-air launch!");
    }

    #[test]
    fn kiln_warden_unlocks_single_face_spikes_shatters_rime_and_persists_gates_in_cube2() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;

        // Clear Room 20 (`THE FIRST KILN`) -> unlocks Frost Spikes!
        g.enter_room(20, 240.0, 240.0, None);
        g.world.boss_drop_timer = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.spikes_unlocked);
        g.world.dialogue = None;

        // Verify directional single-face `SpikeFace` follows D-pad direction!
        let _ = g.step_frame(InputState { p1: btn::UP, p2: 0 }, false, true, false);
        assert!(g.world.spikes_out && g.world.spike_face == SpikeFace::Up);
        let _ = g.step_frame(InputState { p1: btn::LEFT, p2: 0 }, false, true, false);
        assert_eq!(g.world.spike_face, SpikeFace::Left);

        // Shatter `RimeBarrier` in Room 22 (`RIME RELIQUARY`) ONLY with Spikes active!
        g.enter_room(22, 372.0, 240.0, None);
        g.world.slide_timer = 14;
        g.world.vx = 5.4;
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, false, false);
        assert!(!g.world.rooms[22].barriers[0].broken, "Unspiked slide must bounce off RimeBarrier!");
        g.world.hitstop = 0;
        g.world.px = 376.0;
        g.world.slide_timer = 14;
        g.world.vx = 5.4;
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, true, false);
        assert!(g.world.rooms[22].barriers[0].broken, "Spiked slide must shatter RimeBarrier!");

        // Strike Shortcut Lever in Room 23 (`PENITENT LIFT`) -> opens Gate #1 & persists in `cube2`!
        g.world.hitstop = 0;
        g.enter_room(23, 112.0, 96.0, None);
        assert!(g.is_door_gated_closed(23, DoorSide::Up));
        g.world.slide_timer = 10;
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(!g.is_door_gated_closed(23, DoorSide::Up));
        assert!(!g.is_door_gated_closed(4, DoorSide::Down));

        let enc = g.export_meta();
        assert!(enc.starts_with("cube2,"));
        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert!(g2.world.spikes_unlocked);
        assert!(!g2.is_door_gated_closed(4, DoorSide::Down));
        assert!(g2.world.rooms[22].barriers[0].broken);
    }
}
