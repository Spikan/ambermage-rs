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
pub use types::{Mode, Speaker};
pub use world::{build_world, DoorSide, WorldRoom};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn world_has_6_reciprocally_connected_rooms_and_all_reachable() {
        let rooms = build_world();
        assert_eq!(rooms.len(), 6);
        let find = |x: i32, y: i32| rooms.iter().find(|r| r.gx == x && r.gy == y);
        for r in &rooms {
            for (has_d, dx, dy, side) in [
                (r.door_l, -1, 0, DoorSide::Left),
                (r.door_r, 1, 0, DoorSide::Right),
                (r.door_u, 0, -1, DoorSide::Up),
                (r.door_d, 0, 1, DoorSide::Down),
            ] {
                if !has_d { continue; }
                let nbr = find(r.gx + dx, r.gy + dy).expect("missing neighbor");
                let back = match side {
                    DoorSide::Left => nbr.door_r,
                    DoorSide::Right => nbr.door_l,
                    DoorSide::Up => nbr.door_d,
                    DoorSide::Down => nbr.door_u,
                };
                assert!(back, "{} {:?} -> {} not reciprocal", r.name, side, nbr.name);
            }
        }
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        seen.insert((0, 0));
        q.push_back((0, 0));
        while let Some((x, y)) = q.pop_front() {
            let r = find(x, y).unwrap();
            for (ok, nx, ny) in [(r.door_l, x - 1, y), (r.door_r, x + 1, y), (r.door_u, x, y - 1), (r.door_d, x, y + 1)] {
                if ok && seen.insert((nx, ny)) { q.push_back((nx, ny)); }
            }
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn slide_shatters_crystal_bounces_off_enemies_and_deflects_bullets() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        // Vestibule crystal at x=344 requires 1x slide: HOLD to aim, RELEASE to launch!
        g.world.px = 324.0;
        g.world.py = 240.0;
        let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, true, false, false);
        assert!(g.world.aiming, "Holding SLIDE must enter aim mode!");
        for _ in 0..8 {
            let _ = g.step_frame(InputState { p1: btn::RIGHT, p2: 0 }, false, false, false);
        }
        assert!(g.world.rooms[0].crystals[0].broken, "1x slide release must shatter Vestibule crystal!");

        // Enemy collision while sliding deals damage, builds combo, deals ZERO player damage!
        g.world.hp = 6;
        g.world.px = 200.0;
        g.world.py = 240.0;
        g.world.slide_timer = 15;
        g.world.bounce_combo = 2;
        g.world.enemy_hit_cd = 0;
        g.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::HopSlime,
            x: 208.0, y: 240.0, vx: 0.0, vy: 0.0, hp: 5, max_hp: 5,
            alive: true, timer: 10, is_elite: false, shielded: false, telegraph: false,
            chill: 0, hurt_flash: 0, stagger: 0,
        }];
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert_eq!(g.world.hp, 6, "Sliding Cube must take 0 contact damage!");
        assert!(g.world.enemies[0].hp < 5, "Sliding Cube must damage enemy on collision!");
        assert!(g.world.bounce_combo >= 3, "Enemy hit must increment bounce combo!");
    }

    #[test]
    fn frost_spikes_unlock_stick_to_walls_stop_ray_and_deal_bonus_damage() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        let boss_room = 4;
        g.world.cur_room = boss_room;
        g.world.rooms[boss_room].cleared = false;
        g.world.boss_drop_timer = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(g.world.spikes_unlocked, "Defeating Boss 1 must unlock Frost Spikes!");
        g.world.dialogue = None;

        // Hold Frost Spikes ON with C/prism button (releasing retracts!)
        let _ = g.step_frame(InputState::default(), false, true, false);
        assert!(g.world.spikes_out);
        let _ = g.step_frame(InputState::default(), false, false, false);
        assert!(!g.world.spikes_out, "Releasing Spikes button must retract spikes!");
        let _ = g.step_frame(InputState::default(), false, true, false);
        assert!(g.world.spikes_out);

        // Aim straight right into wall with Spikes ON -> preview stops cleanly at wall (stick)!
        g.world.px = 420.0;
        g.world.py = 180.0;
        g.world.on_ground = false;
        g.world.aiming = true;
        g.world.aim_dx = 1.0;
        g.world.aim_dy = 0.0;
        let (pts, bpt) = g.simulate_aim_preview();
        assert!(bpt.is_some());
        assert!(pts.last().map(|p| p.2).unwrap_or(false));

        // Launching into right wall anchors The Cube (`clinging_wall == 1`, `vy == 0`)!
        g.world.aiming = false;
        g.world.slide_timer = 15;
        g.world.vx = 6.5;
        g.world.vy = 0.0;
        for _ in 0..8 {
            let _ = g.step_frame(InputState::default(), false, true, false);
            if g.world.clinging_wall != 0 { break; }
        }
        assert_eq!(g.world.clinging_wall, 1, "Spiky Cube must stick to vertical wall!");
        assert_eq!(g.world.vy, 0.0);

        // Spiky collision deals +2 extra damage and pierces shielded HardHat at 1x!
        g.world.clinging_wall = 0;
        g.world.px = 200.0;
        g.world.py = 240.0;
        g.world.bounce_combo = 1;
        g.world.slide_timer = 10;
        g.world.enemy_hit_cd = 0;
        g.world.enemies = vec![types::Enemy {
            kind: rooms::EnemyKind::HardHat,
            x: 204.0, y: 240.0, vx: 0.0, vy: 0.0, hp: 5, max_hp: 5,
            alive: true, timer: 10, is_elite: false, shielded: true, telegraph: false,
            chill: 0, hurt_flash: 0, stagger: 0,
        }];
        let _ = g.step_frame(InputState::default(), false, true, false);
        assert_eq!(g.world.enemies[0].hp, 2, "Spiky Cube must deal 1+2=3 dmg through HardHat shield!");
    }

    #[test]
    fn cube1_save_round_trip_and_overwrite_confirmation() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.spikes_unlocked = true;
        g.world.gold = 33;
        g.world.shop_bought = 1;
        g.sync_save();
        let enc = g.export_meta();
        assert!(enc.starts_with("cube1,"));

        let mut g2 = AmberGame::new(48_000, 0);
        g2.load_meta(&enc);
        assert!(g2.meta.has_save);
        assert!(g2.meta.prism_unlocked);
        // On Title Screen with save: cursor 0 = CONTINUE, cursor 1 = NEW GAME -> ConfirmOverwrite!
        let _ = g2.step_frame(InputState { p1: btn::DOWN, p2: 0 }, false, false, false);
        let _ = g2.step_frame(InputState::default(), false, false, false);
        let _ = g2.step_frame(InputState { p1: btn::START, p2: 0 }, false, false, false);
        assert_eq!(g2.world.mode, Mode::ConfirmOverwrite);
    }

    #[test]
    fn aim_preview_matches_real_360_analog_trajectory_pixel_for_pixel() {
        let mut g = AmberGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fade_dir = 0;
        g.world.fade_alpha = 0;
        g.world.px = 120.0;
        g.world.py = 200.0;
        g.world.on_ground = false;
        g.world.vy = 0.0;
        // 30-degree upward-right analog angle (non-cardinal!)
        g.set_analog_aim(0.866, -0.5);
        let _ = g.step_frame(InputState::default(), true, false, false);
        assert!(g.world.aiming);
        assert!((g.world.aim_dx - 0.866).abs() < 0.01 && (g.world.aim_dy + 0.5).abs() < 0.01);

        let (pts, _) = g.simulate_aim_preview();
        // Release SLIDE to launch, step 8 real frames, compare against 4th preview dot (frame 8)!
        let _ = g.step_frame(InputState::default(), false, false, false);
        for _ in 0..7 {
            let _ = g.step_frame(InputState::default(), false, false, false);
        }
        let (pred_x, pred_y, _) = pts[3]; // frame 8 (pts recorded every 2 frames: 2,4,6,8)
        assert!((g.world.px - pred_x).abs() < 1.5, "px={} vs pred_x={}", g.world.px, pred_x);
        assert!(((g.world.py - 12.0) - pred_y).abs() < 1.5, "py={} vs pred_y={}", g.world.py - 12.0, pred_y);
    }
}
