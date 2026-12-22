pub mod art;
pub mod audio;
pub mod font;
pub mod wav;
pub mod ym2612;
pub mod game;
pub mod gfx;
pub mod items;
mod json;
pub mod ldtk;
pub mod png_sheet;
pub mod render;
pub mod rooms;
pub mod save;
pub mod sprites;
pub mod traits;
pub mod types;
pub mod world;

pub use audio::{ChiptuneEngine, Sfx};
pub use font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
pub use game::CubeGame;
pub use items::{ItemId, Stats};
pub use ldtk::{apply_ldtk_overrides, export_act1_ldtk};
pub use png_sheet::{SpriteBank, SpriteKey};
pub use rooms::{floor_biome, Biome, PedestalKind, RoomKind};
pub use save::MetaSave;
pub use traits::{btn, InputState};
pub use types::{InputDevice, Mode, Speaker, SpikeFace};
pub use world::{build_world, DoorLink, DoorSide, WorldRoom};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn act1_world_has_10_rooms_zero_overlaps_exact_32px_links_and_third_person_dialogue() {
        let rooms = build_world();
        assert_eq!(rooms.len(), 10, "Act 1 must have 10 focused rooms!");

        for r in &rooms {
            for line in &r.tablets {
                for cl in &line.cube_lines {
                    assert!(
                        !cl.contains(" I ") && !cl.starts_with("I ") && !cl.contains("I'm"),
                        "Cube dialogue must be strictly third-person: {cl}"
                    );
                }
            }
        }

        // Verify 0 LDtk world-space overlaps
        for i in 0..rooms.len() {
            let a = &rooms[i];
            let (ax0, ay0) = (a.world_x, a.world_y);
            let (ax1, ay1) = (ax0 + a.w as i32 * 16, ay0 + a.h as i32 * 16);
            for b in rooms.iter().skip(i + 1) {
                let (bx0, by0) = (b.world_x, b.world_y);
                let (bx1, by1) = (bx0 + b.w as i32 * 16, by0 + b.h as i32 * 16);
                assert!(
                    !(ax0 < bx1 && ax1 > bx0 && ay0 < by1 && ay1 > by0),
                    "Room overlap: {} <-> {}",
                    a.name,
                    b.name
                );
            }
        }

        // Verify every DoorLink is reciprocal, strictly orthogonal, and exactly 32px apart
        for r in &rooms {
            for d in &r.doors {
                let nbr = rooms
                    .get(d.target_room)
                    .unwrap_or_else(|| panic!("{} {:?} missing target room {}!", r.name, d.side, d.target_room));
                let bd = nbr
                    .doors
                    .iter()
                    .find(|bd| bd.target_room == r.id && bd.side == d.side.opposite() && bd.gate_flag == d.gate_flag)
                    .unwrap_or_else(|| panic!("{} {:?} -> {} not reciprocal!", r.name, d.side, nbr.name));
                match d.side {
                    DoorSide::Right => {
                        assert_eq!(nbr.world_x - (r.world_x + r.w as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                        assert_eq!(r.world_y + d.pos as i32 * 16, nbr.world_y + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                    }
                    DoorSide::Left => {
                        assert_eq!(r.world_x - (nbr.world_x + nbr.w as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                        assert_eq!(r.world_y + d.pos as i32 * 16, nbr.world_y + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                    }
                    DoorSide::Down => {
                        assert_eq!(nbr.world_y - (r.world_y + r.h as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                        assert_eq!(r.world_x + d.pos as i32 * 16, nbr.world_x + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                    }
                    DoorSide::Up => {
                        assert_eq!(r.world_y - (nbr.world_y + nbr.h as i32 * 16), 32, "Gap R{}->R{}", r.id, nbr.id);
                        assert_eq!(r.world_x + d.pos as i32 * 16, nbr.world_x + bd.pos as i32 * 16, "Align R{}->R{}", r.id, nbr.id);
                    }
                }
            }
        }

        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        seen.insert(0usize);
        q.push_back(0usize);
        while let Some(idx) = q.pop_front() {
            for d in &rooms[idx].doors {
                if seen.insert(d.target_room) {
                    q.push_back(d.target_room);
                }
            }
        }
        assert_eq!(seen.len(), 10, "All 10 Act 1 rooms must be connected!");
    }

    #[test]
    fn room_supports_multiple_doors_on_same_wall_with_independent_gates() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        g.world.fx.room_grace = 0;

        // Add a second Right exit high on Room 0 (row 3 -> Room 2) and keep a gated Right exit at row 11 (-> Room 1).
        g.world.rooms[0].doors[0].gate_flag = Some(0);
        g.world.rooms[0].doors.push(DoorLink {
            side: DoorSide::Right,
            pos: 3,
            target_room: 2,
            spawn_x: 40.0,
            spawn_y: 120.0,
            gate_flag: None,
        });

        // Stepping into the high open door must transition to Room 2 at its explicit spawn coords.
        let rw = g.world.rooms[0].w as f32 * 16.0;
        g.world.player.px = rw - 10.0;
        g.world.player.py = 5.0 * 16.0;
        g.world.player.vx = 0.0;
        g.world.player.vy = 0.0;
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.cur_room, 2, "Upper open door must route to its explicit target_room!");
        assert!((g.world.player.px - 40.0).abs() < 1.0 && (g.world.player.py - 120.0).abs() < 2.0);
    }

    #[test]
    fn double_tap_ice_skate_glide_carries_momentum_into_long_jump_and_skids_on_turn() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;

        // Single hold RIGHT = normal walk (~2.65 after smooth 5-frame acceleration)
        for _ in 0..6 {
            let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        }
        assert!(!g.world.player.skating);
        let walk_v = g.world.player.vx;
        assert!((walk_v - 2.65).abs() < 0.1);

        // Earned momentum glides smoothly with Down and responds immediately to braking/reversal!
        g.world.player.vx = 5.2;
        g.world.player.skating = true;
        for _ in 0..8 {
            let _ = g.step_frame(
                InputState {
                    buttons: btn::DOWN,
                },
                false,
                false,
            );
        }
        assert!(g.world.player.skating, "Holding Down while gliding must preserve slope flow!");
        assert!(
            g.world.player.vx > 4.8,
            "Down-tuck glide must preserve momentum (got {})",
            g.world.player.vx
        );

        // Jump while gliding -> preserves high horizontal momentum mid-air!
        let _ = g.step_frame(
            InputState {
                buttons: btn::RIGHT | btn::JUMP,
            },
            false,
            false,
        );
        assert!(!g.world.player.on_ground && g.world.player.skating && g.world.player.vx > 4.5);

        // Land and brake left -> responsive turnaround instead of locked sliding!
        g.world.player.on_ground = true;
        g.world.player.py = 240.0;
        g.world.player.vy = 0.0;
        let v_before = g.world.player.vx;
        let _ = g.step_frame(InputState { buttons: btn::LEFT }, false, false);
        assert!(
            g.world.player.vx < v_before - 0.5,
            "Opposing input on ground must brake immediately (before={v_before}, after={})",
            g.world.player.vx
        );
    }

    #[test]
    fn quick_tap_tackle_hold_aim_360_preview_and_grounded_mouse_upward_dash() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;

        // 1. Quick-Tap (< 8f): instant zero-slowdown Ice Tackle!
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, true, false);
        assert!(!g.world.player.aiming && g.world.player.hold_charge == 1);
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        assert!(g.world.player.slide_timer > 0 && !g.world.player.is_heavy_launch && g.world.player.vx > 5.0);

        // 2. Hold (>= 8f): Bullet-Time Aim & pixel-exact 360° preview parity!
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        g.world.player.px = 280.0;
        g.world.player.py = 200.0;
        g.world.player.on_ground = false;
        g.world.player.vy = 0.0;
        g.unlock_power("aim_launch");
        g.set_analog_aim(0.866, -0.5);
        for _ in 0..8 {
            let _ = g.step_frame(InputState::default(), true, false);
        }
        assert!(g.world.player.aiming);
        let (pts, _) = g.simulate_aim_preview();
        let _ = g.step_frame(InputState::default(), false, false);
        for _ in 0..7 {
            let _ = g.step_frame(InputState::default(), false, false);
        }
        let (pred_x, pred_y, _) = pts[3];
        assert!((g.world.player.px - pred_x).abs() < 1.5);
        assert!(((g.world.player.py - 12.0) - pred_y).abs() < 1.5);

        // 3. Grounded mouse-only upward dash (both held release & quick-click)!
        g.restart(0, true);
        g.unlock_power("aim_launch");
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        g.set_analog_aim(0.25, -0.96);
        for _ in 0..9 {
            let _ = g.step_frame(InputState::default(), true, false);
        }
        g.set_analog_aim(0.0, 0.0);
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(!g.world.player.on_ground && g.world.player.vy < -5.0 && g.world.player.py < 236.0);

        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;
        g.set_analog_aim(0.0, -1.0);
        let _ = g.step_frame(InputState::default(), true, false);
        g.set_analog_aim(0.0, 0.0);
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(!g.world.player.on_ground && g.world.player.vy < -4.5 && g.world.player.py < 236.0);
    }

    #[test]
    fn shield_acolyte_flank_physical_cube_relics_and_cube3_save_round_trip() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;

        // Grant GlacierCore (+1 impact damage) & RimeHeart (+2 Max HP)
        g.grant_item(ItemId::GlacierCore);
        g.grant_item(ItemId::RimeHeart);
        assert_eq!(g.world.progress.stats.max_hp, 8);
        assert_eq!(g.world.progress.stats.bonus_damage, 1);

        // Frontal block on ShieldAcolyte vs. 3-dmg flank punish (2 heavy + 1 GlacierCore)!
        g.world.player.px = 228.0;
        g.world.player.py = 240.0;
        g.world.player.slide_timer = 12;
        g.world.player.is_heavy_launch = true;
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
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.enemies[0].hp, 4);

        g.world.fx.hitstop = 0;
        g.world.player.px = 252.0;
        g.world.player.py = 240.0;
        g.world.player.slide_timer = 12;
        g.world.player.is_heavy_launch = true;
        g.world.player.enemy_hit_cd = 0;
        g.world.enemies[0].stagger = 0;
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.enemies[0].hp, 1, "Flank heavy launch + GlacierCore must deal 3 dmg!");

        // Boss room left exit (R7 -> R8) AND Cryo Sanctuary left exit (R3 -> R8) stay sealed until The Kiln Warden falls!
        g.world.fx.hitstop = 0;
        g.enter_room(7, 496.0, 320.0, None);
        assert!(g.is_door_gated_closed(7, DoorSide::Left), "Boss left exit must be sealed before kill!");
        assert!(g.is_door_gated_closed(3, DoorSide::Left), "R3->R8 must be sealed before kill to prevent soft-lock!");
        assert!(g.is_door_gated_closed(8, DoorSide::Right), "Cooling Flue exits must be sealed before kill!");
        assert!(g.world.rooms[8].barriers[0].h >= 80.0, "Cooling Flue barrier must seal the 80px alcove opening!");
        assert!(
            g.world.rooms[8].pedestals[0].x - g.world.rooms[8].barriers[0].x > 60.0,
            "RimeHeart pedestal must sit deep behind the Rime Barrier!"
        );
        g.world.fx.boss_drop_timer = 0;
        g.world.enemies.clear();
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(g.world.progress.spikes_unlocked);
        assert!(!g.is_door_gated_closed(7, DoorSide::Left), "Boss left exit must open after kill!");
        assert!(!g.is_door_gated_closed(3, DoorSide::Left), "R3->R8 must open after kill!");
        g.world.dialogue = None;

        let _ = g.step_frame(InputState { buttons: btn::UP }, false, true);
        assert!(g.world.player.spikes_out && g.world.player.spike_face == SpikeFace::Up);

        g.world.fx.hitstop = 0;
        g.enter_room(8, 308.0, 340.0, None);
        g.world.player.slide_timer = 14;
        g.world.player.vx = 5.4;
        let _ = g.step_frame(InputState { buttons: btn::RIGHT }, false, true);
        assert!(g.world.rooms[8].barriers[0].broken);

        let enc = g.export_meta();
        assert!(enc.starts_with("cube3;"));
        let mut g2 = CubeGame::new(48_000, 0);
        g2.load_meta(&enc);
        g2.continue_from_save();
        assert!(g2.world.progress.spikes_unlocked);
        assert_eq!(g2.world.progress.stats.max_hp, 8);
        assert!(g2.world.rooms[8].barriers[0].broken);
    }

    #[test]
    fn stele_ignores_up_while_airborne_or_hurt_and_ashton_cameo_works() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_dir = 0;
        g.world.fx.fade_alpha = 0;

        // Place directly on Room 0's cold-open Prank'd stele while airborne -> UP must NOT trigger!
        g.enter_room(0, 780.0, 224.0, None);
        g.world.player.on_ground = false;
        g.world.player.vy = -3.0;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        assert!(g.world.dialogue.is_none(), "Stele must NOT open while jumping!");

        // Grounded + hurt knockback -> UP must NOT trigger!
        let _ = g.step_frame(InputState::default(), false, false);
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        g.world.player.vy = 0.0;
        g.world.player.hurt_timer = 20;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        assert!(g.world.dialogue.is_none(), "Stele must NOT open during hurt knockback!");

        // Grounded + calm -> UP opens stele cleanly!
        let _ = g.step_frame(InputState::default(), false, false);
        g.world.player.hurt_timer = 0;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        assert!(g.world.dialogue.is_some());
        g.world.dialogue = None;

        // Ashton cameo in Room 3 (`CRYO SANCTUARY`) trades Cube <-> Ashton banter!
        let _ = g.step_frame(InputState::default(), false, false);
        g.enter_room(3, 360.0, 240.0, None);
        g.world.player.on_ground = true;
        g.world.player.vy = 0.0;
        g.world.player.hurt_timer = 0;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        let dlg = g.world.dialogue.as_ref().expect("Ashton must talk when grounded UP is pressed!");
        assert_eq!(dlg.current_speaker(), Speaker::Cube);
        assert!(dlg.page_speakers.contains(&Speaker::Ashton));
        g.world.dialogue = None;

        // Talking again after a death triggers reactive death banter!
        let _ = g.step_frame(InputState::default(), false, false);
        g.world.progress.deaths = 1;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        let dlg2 = g.world.dialogue.as_ref().expect("Ashton must react to player death!");
        assert!(dlg2.pages[0].contains("melted a little out there"));
        g.world.dialogue = None;

        // Talking again after defeating the boss triggers reactive boss banter!
        let _ = g.step_frame(InputState::default(), false, false);
        g.world.progress.bosses_defeated = 1;
        let _ = g.step_frame(InputState { buttons: btn::UP }, false, false);
        let dlg3 = g.world.dialogue.as_ref().expect("Ashton must react to boss kill!");
        assert!(dlg3.pages[0].contains("furnace guy"));

        // Ensure no tablet references phantom statues / crying stone figures
        for r in &g.world.rooms {
            for t in &r.tablets {
                for l in &t.cube_lines {
                    assert!(!l.contains("statue person") && !l.contains("crying stone"));
                }
            }
        }
    }

    #[test]
    fn new_game_starts_in_frost_causeway_and_moat_fall_teaches_mechanics() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Title;
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.menu.title_cursor = 0;
        let _ = g.step_frame(InputState { buttons: btn::JUMP }, false, false);
        assert!(g.world.menu.pending_start_new);

        // Advance through title fade-out directly into Mode::Playing (no tutorial wall!)
        for _ in 0..30 {
            let _ = g.step_frame(InputState::default(), false, false);
            if g.world.mode == Mode::Playing {
                break;
            }
        }
        assert_eq!(g.world.mode, Mode::Playing, "New Game must drop straight into Room 0!");
        assert_eq!(g.world.rooms[g.world.cur_room].key, "frost_causeway");

        // Falling down the sheer moat deals 1 dmg, grants i-frames, recovers before pit & triggers hint!
        let prev_hp = g.world.player.hp;
        let prev_armor = g.world.player.soul_hp;
        g.world.player.px = 560.0;
        g.world.player.py = 310.0;
        g.world.player.vy = 6.0;
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(
            (g.world.player.hp + g.world.player.soul_hp),
            (prev_hp + prev_armor) - 1,
            "Pit fall must deal exactly 1 point of damage!"
        );
        assert!(g.world.player.hurt_timer >= 55, "Pit fall must grant short invincibility!");
        assert!(g.world.player.py <= 240.5, "Player must respawn cleanly onto the drawbridge lip!");
        assert!(g.world.player.px < 460.0, "Player must respawn before the drawbridge kicker!");
        let dlg = g.world.dialogue.as_ref().expect("First moat fall must trigger Cube's mechanic hint!");
        assert!(dlg.pages[0].contains("ramp"), "Hint must mention hitting the ramp with speed!");
    }

    #[test]
    fn input_device_switches_prompts_cleanly_across_modes() {
        let mut g = CubeGame::new(48_000, 0);
        assert_eq!(g.world.input.input_device, InputDevice::KeyboardMouse);
        assert_eq!(g.world.input.input_device.jump(), "Z");
        assert_eq!(g.world.input.input_device.dash(), "X");

        g.set_input_device(InputDevice::PlayStation);
        assert_eq!(g.world.input.input_device.jump(), "X");
        assert_eq!(g.world.input.input_device.dash(), "Square");
        assert_eq!(g.world.input.input_device.spikes(), "L1");
        assert_eq!(g.world.input.input_device.map(), "Share");
        assert_eq!(g.world.input.input_device.pause(), "Options");

        g.set_input_device(InputDevice::Xbox);
        assert_eq!(g.world.input.input_device.jump(), "A");
        assert_eq!(g.world.input.input_device.back(), "B");
        assert_eq!(g.world.input.input_device.spikes(), "LB");
        assert_eq!(g.world.input.input_device.map(), "View");
        assert_eq!(g.world.input.input_device.pause(), "Menu");

        g.set_input_device(InputDevice::Touch);
        assert_eq!(g.world.input.input_device.tutorial_tap_chip(), "SWIPE");
        assert_eq!(g.world.input.input_device.tutorial_begin_prompt(), "Tap Jump to begin");

        // Smoke-render every prompt-bearing screen under each device
        for id in 0..4u8 {
            g.set_input_device(InputDevice::from_id(id));
            for mode in [
                Mode::Title,
                Mode::DashTutorial,
                Mode::Playing,
                Mode::PauseMenu,
                Mode::StatsView,
                Mode::Dead,
                Mode::Won,
            ] {
                g.world.mode = mode;
                g.world.menu.show_controls = mode == Mode::Title;
                g.render();
            }
        }
    }

    #[test]
    fn mouse_wheel_hover_and_clicks_navigate_menus_cleanly() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Title;
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.menu.title_cursor = 0;

        // Scroll wheel down moves title cursor 0 -> 1
        g.mouse_scroll(1);
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.menu.title_cursor, 1);

        // Scroll wheel up moves title cursor 1 -> 0
        g.mouse_scroll(-1);
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.menu.title_cursor, 0);

        // Hover over "Controls" (index 1 when no save -> y = 160)
        g.mouse_menu_move(112.0, 160.0);
        assert_eq!(g.world.menu.title_cursor, 1);

        // Left-click "Controls" opens Controls overlay; right-click closes it
        g.mouse_menu_click(112.0, 160.0, false);
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(g.world.menu.show_controls);
        g.mouse_menu_click(112.0, 160.0, true);
        let _ = g.step_frame(InputState::default(), false, false);
        assert!(!g.world.menu.show_controls);

        // Pause menu scroll + right-click resumes Playing
        g.world.mode = Mode::PauseMenu;
        g.world.menu.pause_cursor = 0;
        g.mouse_scroll(1);
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.menu.pause_cursor, 1);
        g.mouse_menu_click(240.0, 120.0, true);
        let _ = g.step_frame(InputState::default(), false, false);
        assert_eq!(g.world.mode, Mode::Playing);
    }

    #[test]
    fn ym2612_audio_renders_smoothly_without_clipping_or_hard_pops() {
        let mut eng = ChiptuneEngine::new(48_000);
        eng.trigger_bounce(2);
        let mut max_abs = 0i32;
        let mut max_delta = 0i32;
        let mut prev = 0i32;
        for f in 0..90 {
            if f == 20 {
                eng.trigger(Sfx::Kill);
            } else if f == 40 {
                eng.trigger(Sfx::Shatter);
            } else if f == 60 {
                eng.trigger(Sfx::Jump);
            }
            let buf = eng.step_frame_stereo_floor(true, false, 1);
            for s in buf.iter().step_by(2) {
                let v = *s as i32;
                max_abs = max_abs.max(v.abs());
                max_delta = max_delta.max((v - prev).abs());
                prev = v;
            }
        }
        assert!(max_abs > 1000, "Audio output must be clearly audible (got {max_abs})");
        assert!(max_abs < 32_767, "Audio output must not hard-clip (got {max_abs})");
        assert!(max_delta < 14_000, "Audio must not have hard sample pops (got {max_delta})");
    }

    #[test]
    fn custom_pcm_wav_sfx_loads_and_mixes_cleanly() {
        let mut wav = Vec::new();
        let data_len = 800u32 * 2;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&48_000u32.to_le_bytes());
        wav.extend_from_slice(&(48_000u32 * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        for i in 0..800u32 {
            let s = ((i as f32 * 0.1).sin() * 16000.0) as i16;
            wav.extend_from_slice(&s.to_le_bytes());
        }

        let mut eng = ChiptuneEngine::new(48_000);
        eng.music_enabled = false;
        assert!(eng.load_sfx_wav(Sfx::Shatter, &wav));
        eng.trigger(Sfx::Shatter);
        let out = eng.step_frame_stereo(false, false);
        assert!(out.iter().any(|&v| v.abs() > 1000), "Custom WAV SFX must mix audibly!");
    }

    #[test]
    fn ldtk_export_round_trips_all_10_rooms_and_png_sprite_overrides_blit() {
        let rooms = build_world();
        let json = export_act1_ldtk(&rooms);
        assert!(json.contains("\"jsonVersion\": \"1.5.3\""));
        assert!(json.contains("Room_00_FROST_CAUSEWAY"));
        assert!(json.contains("Room_09_"));

        let mut g = CubeGame::new(48_000, 0);
        let n = g.load_ldtk_json(&json).expect("LDtk export must parse cleanly!");
        assert_eq!(n, 10);
        assert_eq!(g.world.rooms[1].bumpers.len(), rooms[1].bumpers.len());
        assert_eq!(g.world.rooms[3].ashton, rooms[3].ashton);
        assert_eq!(g.world.rooms[7].spawns.len(), rooms[7].spawns.len());
        for (i, r) in rooms.iter().enumerate() {
            assert_eq!(g.world.rooms[i].boss_id, r.boss_id, "R{i} boss_id mismatch");
            assert_eq!(g.world.rooms[i].pedestals.len(), r.pedestals.len(), "R{i} pedestals mismatch");
            assert_eq!(g.world.rooms[i].doors.len(), r.doors.len(), "R{i} doors mismatch");
            assert_eq!(g.world.rooms[i].tablets.len(), r.tablets.len(), "R{i} tablets mismatch");
            for (d_got, d_exp) in g.world.rooms[i].doors.iter().zip(r.doors.iter()) {
                assert_eq!(d_got.side, d_exp.side);
                assert_eq!(d_got.pos, d_exp.pos);
                assert_eq!(d_got.target_room, d_exp.target_room);
                assert_eq!(d_got.gate_flag, d_exp.gate_flag);
            }
        }

        // Custom 4x4 RGBA sprite override blits cleanly onto framebuffer
        let rgba = vec![0x11, 0xCC, 0xFF, 0xFF].repeat(16);
        assert!(g.sprites.set_rgba(SpriteKey::Cube, 4, 4, &rgba));
        assert!(g.sprites.has(SpriteKey::Cube));
        g.world.mode = Mode::Playing;
        g.render();
    }

    #[test]
    fn held_escape_never_strobes_pause_and_cancel_dismisses_title_controls() {
        let mut g = CubeGame::new(48_000, 0);
        // Title Screen Controls dismissed cleanly by btn::CANCEL & btn::ESCAPE
        g.world.mode = Mode::Title;
        g.world.menu.show_controls = true;
        g.step_frame(InputState { buttons: btn::CANCEL }, false, false);
        assert!(!g.world.menu.show_controls, "btn::CANCEL must close Title Controls!");
        g.step_frame(InputState::default(), false, false);

        g.world.menu.show_controls = true;
        g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
        assert!(!g.world.menu.show_controls, "btn::ESCAPE must close Title Controls!");
        g.step_frame(InputState::default(), false, false);

        // Holding btn::ESCAPE across 10 consecutive frames in Playing must enter PauseMenu ONCE and stay paused!
        g.world.mode = Mode::Playing;
        for f in 0..10 {
            g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
            assert_eq!(
                g.world.mode,
                Mode::PauseMenu,
                "Held Escape strobed out of PauseMenu on frame {f}!"
            );
        }
        // Release Escape, then press again -> returns to Playing cleanly!
        g.step_frame(InputState::default(), false, false);
        g.step_frame(InputState { buttons: btn::ESCAPE }, false, false);
        assert_eq!(g.world.mode, Mode::Playing);
    }

    #[test]
    fn cancel_aborts_overwrite_save_and_ashton_seen_and_wins_persist() {
        let mut g = CubeGame::new(48_000, 0);
        g.meta.has_save = true;
        g.meta.wins = 2;
        g.meta.gold = 99;
        g.meta.mark_item(ItemId::RimeHeart);
        g.world.mode = Mode::ConfirmOverwrite;
        g.world.menu.overwrite_cursor = 0; // "Yes, Begin Anew" highlighted
        // Flushing save while on ConfirmOverwrite must NOT overwrite existing save with blank world!
        g.flush_save();
        assert_eq!(g.meta.gold, 99);
        assert!(g.meta.items_mask != 0);
        // Pressing B / Circle (btn::CANCEL) must cancel, NEVER confirm save wipe!
        g.step_frame(InputState { buttons: btn::CANCEL }, false, false);
        assert_eq!(g.world.mode, Mode::Title);
        assert!(!g.world.menu.pending_start_new);

        // Flush save preserves ashton_seen across encode/decode
        g.world.mode = Mode::Playing;
        g.world.progress.ashton_seen = 0b10101;
        g.world.progress.gold = 77;
        g.flush_save();
        let enc = g.export_meta();
        let dec = MetaSave::decode(&enc);
        assert_eq!(dec.ashton_seen, 0b10101);
        assert_eq!(dec.gold, 77);
        assert_eq!(dec.wins, 2);

        // Legacy 17-field cube2 saves still decode safely
        let legacy = "cube2,1,4,31,0,0,1,0,1,0,0,50,2,1,3600,3,5";
        let leg = MetaSave::decode(legacy);
        assert!(leg.has_save);
        assert_eq!(leg.gold, 50);
        assert_eq!(leg.ashton_seen, 0);
    }

    #[test]
    fn coins_bounce_off_solid_walls_and_land_on_platforms_without_embedding() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        // Room 0 has solid left wall at col 0 (x = 0..16) and platform at row 12 (y = 192, cols 10..15)
        g.world.player.px = 400.0;
        g.world.player.py = 240.0;
        g.world.pickups.clear();
        g.world.pickups.push(crate::types::Pickup {
            kind: crate::types::PickupKind::Coin,
            x: 20.0,
            y: 200.0,
            vx: -6.0,
            vy: 0.0,
            life: 540,
        });
        g.world.pickups.push(crate::types::Pickup {
            kind: crate::types::PickupKind::Coin,
            x: 816.0,
            y: 188.0,
            vx: 0.0,
            vy: 2.0,
            life: 540,
        });
        for _ in 0..8 {
            g.step_frame(InputState::default(), false, false);
        }
        assert_eq!(g.world.pickups.len(), 2);
        assert!(
            g.world.pickups[0].x >= 16.0,
            "Coin embedded into solid left wall: x={}",
            g.world.pickups[0].x
        );
        assert!(
            g.world.pickups[1].y <= 192.5,
            "Coin fell through platform: y={}",
            g.world.pickups[1].y
        );
    }

    #[test]
    fn underside_bell_aim_preview_matches_velocity_direction() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        // Enter Room 2 (has Tarnished Bell at x=240, y=148, r=12)
        g.world.cur_room = 2;
        g.world.player.px = 232.0; // slightly left of bell center (dx < 0)
        g.world.player.py = 196.0; // below bell
        g.world.player.on_ground = false;
        g.world.player.aim_dx = 0.35; // aiming up-and-right (vx > 0) into bottom-left underside!
        g.world.player.aim_dy = -0.94;
        let (pts, bounce) = g.simulate_aim_preview();
        assert!(bounce.is_some(), "Preview must hit the Tarnished Bell!");
        let post: Vec<_> = pts.iter().filter(|p| p.2).collect();
        assert!(post.len() >= 2, "Preview must emit post-bounce trajectory points!");
        let last = post.last().unwrap();
        assert!(
            last.0 > 240.0,
            "Aiming up-right into underside of bell must preview up-right (x > 240), got x={}",
            last.0
        );
    }

    #[test]
    fn all_10_rooms_spawn_entities_in_air_not_entombed_in_solid_masonry() {
        let rooms = build_world();
        for r in &rooms {
            let tile_at = |x: f32, y: f32| {
                let tx = (x / 16.0).floor() as isize;
                let ty = (y / 16.0).floor() as isize;
                if tx < 0 || ty < 0 || tx >= r.w as isize || ty >= r.h as isize {
                    crate::rooms::RoomTile::Solid
                } else {
                    r.tiles[ty as usize * r.w + tx as usize]
                }
            };
            for sp in &r.spawns {
                let probe_y = if sp.kind == crate::rooms::EnemyKind::CenserWisp {
                    sp.y
                } else {
                    sp.y - 6.0
                };
                assert_ne!(
                    tile_at(sp.x, probe_y),
                    crate::rooms::RoomTile::Solid,
                    "Room {} ({}) has entombed {:?} at ({}, {})!",
                    r.id, r.name, sp.kind, sp.x, sp.y
                );
            }
            for u in &r.urns {
                assert_ne!(
                    tile_at(u.x, u.y - 6.0),
                    crate::rooms::RoomTile::Solid,
                    "Room {} ({}) has entombed Urn at ({}, {})!",
                    r.id, r.name, u.x, u.y
                );
            }
            if let Some((sx, sy)) = r.shrine {
                assert_ne!(
                    tile_at(sx, sy - 6.0),
                    crate::rooms::RoomTile::Solid,
                    "Room {} ({}) has entombed Shrine at ({}, {})!",
                    r.id, r.name, sx, sy
                );
            }
        }
        // Verify Room 6 (Kiln Threshold) has pre-boss Cryo Font
        assert!(rooms[6].shrine.is_some(), "Room 6 (Kiln Threshold) must have a Cryo Font!");
    }

    #[test]
    fn aim_cancel_aborts_without_launching_and_spike_pogo_bounces_off_spikes() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        g.world.player.aiming = true;
        g.world.player.aim_ticks = 40;
        g.world.player.air_launches_left = 1;
        g.step_frame(InputState { buttons: btn::CANCEL }, true, false);
        assert!(!g.world.player.aiming, "btn::CANCEL must abort bullet-time aiming!");
        assert_eq!(g.world.player.slide_timer, 0, "Aborted aim must not fire a slide!");
        assert_eq!(g.world.player.air_launches_left, 1, "Aborted aim must not spend air launch!");

        // Downward Frost Spikes pogo cleanly off RoomTile::Spike without taking damage
        g.world.cur_room = 4; // Bell-Rope Nave has floor spikes at row 21 (y=336), cols 13..=24
        g.world.progress.spikes_unlocked = true;
        g.world.player.spikes_out = true;
        g.world.player.spike_face = SpikeFace::Down;
        g.world.player.px = 18.0 * 16.0;
        g.world.player.py = 334.0;
        g.world.player.vy = 5.0;
        g.world.player.slide_timer = 0;
        let hp_before = g.world.player.hp;
        g.step_frame(InputState { buttons: btn::DOWN }, false, true);
        assert_eq!(g.world.player.hp, hp_before, "Downward Spike-Pogo must not hurt player!");
        assert!(g.world.player.vy < 0.0, "Downward Spike-Pogo must bounce player upward!");
    }

    #[test]
    fn holding_direction_does_not_auto_skate() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        assert!(!g.world.player.skating);
        for _ in 0..32 {
            g.step_frame(InputState { buttons: btn::RIGHT }, false, false);
        }
        assert!(
            !g.world.player.skating,
            "Holding a direction must stay at walk speed; Ice-Skate is double-tap only!"
        );
    }

    #[test]
    fn prism_reflectors_redirect_slides_90_degrees_in_live_physics_and_aim_preview() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        // Room 4 (Bell-Rope Nave) has PrismSlash (/) at col 44, row 17 (x=704..720, y=272..288)
        // and PrismBackslash (\) at col 44, row 7 (x=704..720, y=112..128)
        g.world.cur_room = 4;
        g.world.player.px = 684.0;
        g.world.player.py = 290.0;
        g.world.player.on_ground = true;
        g.world.player.aim_dx = 1.0;
        g.world.player.aim_dy = 0.0;
        let (pts, bounce) = g.simulate_aim_preview();
        assert!(bounce.is_some(), "Aiming right into R04 PrismSlash must preview a bounce!");
        let post: Vec<_> = pts.iter().filter(|p| p.2).collect();
        assert!(
            post.last().map(|p| p.1 < 250.0).unwrap_or(false),
            "Sliding right into PrismSlash (/) must preview shooting straight UP!"
        );

        // Live physics: slide right into R04 PrismSlash -> chains straight UP into upper '\' Prism!
        g.world.player.px = 700.0;
        g.world.player.py = 290.0;
        g.world.player.vx = 6.4;
        g.world.player.vy = 0.0;
        g.world.player.slide_timer = 26;
        g.world.player.wall_hit_cd = 0;
        g.step_frame(InputState::default(), false, false);
        assert!(
            g.world.player.vy < -6.0 && g.world.player.vx.abs() < 0.5,
            "Live slide right into PrismSlash (/) must launch straight UP! Got vx={}, vy={}",
            g.world.player.vx,
            g.world.player.vy
        );
    }

    #[test]
    fn ice_kicker_launches_skating_cube_without_disturbing_slow_walk() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        // Room 0 drawbridge has KickerRight at col 30, row 14 (x=480..496, y=224..240)
        g.world.cur_room = 0;
        g.world.player.px = 488.0;
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        g.world.player.skating = false;
        g.world.player.vx = 2.0;
        g.world.player.vy = 0.0;
        g.step_frame(InputState::default(), false, false);
        assert!(g.world.player.vy >= 0.0, "Walking slowly across Ice Kicker must not launch!");

        // Now Slick-slide into the same kicker -> speed-scaled diagonal launch!
        g.world.player.px = 484.0;
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        g.world.player.skating = true;
        g.world.player.vx = 4.25;
        g.world.player.vy = 0.0;
        g.world.player.wall_hit_cd = 0;
        g.step_frame(
            InputState {
                buttons: btn::RIGHT,
            },
            false,
            false,
        );
        assert!(
            g.world.player.vy < -6.0 && g.world.player.vx > 4.0,
            "Sliding fast into KickerRight must launch up-right! Got vx={}, vy={}",
            g.world.player.vx,
            g.world.player.vy
        );
    }

    #[test]
    fn qa_slick_downhill_slope_accelerates_cube_for_moat_kicker() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        // Start at the top of R00's 6-tile opening ski-drop (col 7, row 9)
        g.world.player.px = 112.0;
        g.world.player.py = 144.0;
        g.world.player.on_ground = true;
        g.world.player.vx = 2.0;
        g.world.player.vy = 0.0;
        let v0 = g.world.player.vx;
        for _ in 0..8 {
            g.step_frame(
                InputState {
                    buttons: btn::DOWN,
                },
                false,
                false,
            );
        }
        assert!(
            g.world.player.vx > v0 + 1.0,
            "Slopes must accelerate downhill automatically! start={v0:.2}, end={:.2}",
            g.world.player.vx
        );
    }

    #[test]
    fn interact_works_while_skating_and_spikes_never_tunnel_during_iframes() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;
        // Enter Room 3 (Cryo Sanctuary font)
        g.world.cur_room = 3;
        let (sx, sy) = g.world.rooms[3].shrine.unwrap();
        g.world.player.px = sx;
        g.world.player.py = sy;
        g.world.player.on_ground = true;
        g.world.player.skating = true;
        g.world.player.vx = 4.2;
        g.world.player.vy = 0.0;
        g.step_frame(InputState { buttons: btn::UP }, false, false);
        assert_eq!(g.world.progress.shrine_room, 3, "Up must interact with Shrine even while skating!");
        assert!(!g.world.player.skating, "Interacting while skating should brake cleanly!");

        // Falling onto RoomTile::Spike with hurt_timer > 0 must stop at spike surface (y=336), never tunnel!
        g.world.cur_room = 4; // row 21 (y=336) cols 13..=24 are Spike
        g.world.player.px = 18.0 * 16.0;
        g.world.player.py = 332.0;
        g.world.player.vy = 6.0;
        g.world.player.hurt_timer = 30;
        g.world.player.slide_timer = 0;
        g.world.player.spikes_out = false;
        g.step_frame(InputState::default(), false, false);
        assert!(
            g.world.player.py <= 336.5,
            "Player tunneled through spikes during i-frames! py={}",
            g.world.player.py
        );
    }

    #[test]
    fn room_keys_ashton_scripts_third_person_kicker_preview_and_cube3_saves() {
        let mut g = CubeGame::new(48_000, 0);
        g.world.mode = Mode::Playing;

        // 1. Stable room_by_key lookup
        assert_eq!(g.room_by_key("frost_causeway"), Some(0));
        assert_eq!(g.room_by_key("cryo_sanctuary"), Some(3));
        assert_eq!(g.room_by_key("cooling_flue"), Some(8));
        assert_eq!(g.room_by_key("high_spire_overlook"), Some(9));
        assert_eq!(g.room_by_key("nonexistent"), None);

        // 2. Every Cube line in declarative ASHTON_SCENES stays strictly third-person
        for scene in game::dialogue::ASHTON_SCENES {
            for &(spk, line) in scene.lines {
                if spk == Speaker::Cube {
                    assert!(
                        !line.contains(" I ") && !line.starts_with("I ") && !line.contains("I'm"),
                        "ASHTON_SCENES Cube line must be strictly third-person: {line}"
                    );
                }
            }
        }

        // 3. simulate_aim_preview shares compute_ice_kicker with live movement
        g.world.cur_room = 0;
        g.world.player.px = 456.0;
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        g.world.player.aim_dx = 1.0;
        g.world.player.aim_dy = 0.0;
        let (pts, bounce) = g.simulate_aim_preview();
        assert!(bounce.is_some(), "Aiming right into R00 KickerRight must preview a ski-jump launch!");
        assert!(
            pts.iter().any(|p| p.2 && p.1 < 200.0),
            "Ice Kicker aim preview must arc upward!"
        );

        // 4. cube3 key=value save round-trip preserves unlimited named flags
        let mut s = MetaSave::default();
        s.has_save = true;
        s.gold = 42;
        s.spikes_unlocked = true;
        s.named_flags.insert("act2:clockwork_door_open".into());
        s.named_flags.insert("ashton:camera_gag_01".into());
        let enc3 = s.encode_v3();
        assert!(enc3.starts_with("cube3;"));
        let dec3 = MetaSave::decode(&enc3);
        assert_eq!(dec3, s);
    }

    #[test]
    fn json_ast_parser_handles_escapes_whitespace_and_key_reordering() {
        let sample = r#"{
            "arr": [1, -2, 3.5, true, false, null],
            "text": "quote: \"hi\" slash: \\ nl:\n",
            "nested": { "b": 2, "a": 1 }
        }"#;
        let v = crate::json::JsonValue::parse(sample).expect("valid JSON");
        assert_eq!(v.get("nested").and_then(|n| n.get("a")).and_then(|n| n.as_i32()), Some(1));
        assert_eq!(
            v.get("text").and_then(|n| n.as_str()),
            Some("quote: \"hi\" slash: \\ nl:\n")
        );
        assert_eq!(v.get("arr").and_then(|n| n.as_array()).map(|a| a.len()), Some(6));
        assert!(crate::json::JsonValue::parse("{\"unterminated").is_err());
    }

    #[test]
    fn act1_progression_smoke_test_respects_gates_and_reaches_finale() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        let r = |g: &CubeGame, key: &str| g.room_by_key(key).expect(key);

        // Before Kiln Warden falls, BOTH entrances to Cooling Flue must be sealed!
        let r3 = r(&g, "cryo_sanctuary");
        let r7 = r(&g, "first_kiln");
        let r8 = r(&g, "cooling_flue");
        let r9 = r(&g, "high_spire_overlook");
        assert!(g.is_door_gated_closed(r3, DoorSide::Left), "R3->R8 must be gated pre-boss");
        assert!(g.is_door_gated_closed(r7, DoorSide::Left), "R7->R8 must be gated pre-boss");
        assert!(g.is_door_gated_closed(r8, DoorSide::Right), "R8->R7/R3 must be gated pre-boss");

        // All reachable pre-boss rooms are connected from R0 without crossing gated doors
        let mut seen = std::collections::BTreeSet::new();
        let mut q = std::collections::VecDeque::new();
        seen.insert(0usize);
        q.push_back(0usize);
        while let Some(cur) = q.pop_front() {
            for d in &g.world.rooms[cur].doors {
                if d.gate_flag.is_none() && seen.insert(d.target_room) {
                    q.push_back(d.target_room);
                }
            }
        }
        assert!(seen.contains(&r(&g, "cryo_sanctuary")), "Cryo Sanctuary reachable from start");
        assert!(seen.contains(&r(&g, "bell_rope_nave")), "Bell-Rope Nave reachable from start");
        assert!(seen.contains(&r(&g, "first_kiln")), "First Kiln reachable from start");
        assert!(!seen.contains(&r8), "Cooling Flue must NOT be reachable before boss defeat");
        assert!(
            g.world.rooms[r(&g, "belfry_shaft")]
                .doors
                .iter()
                .any(|d| d.side == DoorSide::Up && d.target_room == r9),
            "Overlook must connect to Belfry Shaft's upper Frost Spikes flue"
        );

        // Defeating Kiln Warden opens gate 1 + grants Frost Spikes, unlocking R8 -> R9!
        g.world.progress.bosses_defeated |= 1;
        g.world.progress.gates_open |= 1 << 1;
        g.world.progress.spikes_unlocked = true;
        assert!(!g.is_door_gated_closed(r3, DoorSide::Left));
        assert!(!g.is_door_gated_closed(r7, DoorSide::Left));
        assert!(!g.is_door_gated_closed(r8, DoorSide::Right));
        assert!(
            g.world.rooms[r9]
                .pedestals
                .iter()
                .any(|p| p.kind == PedestalKind::Relic(ItemId::SpireKeystone)),
            "Overlook must hold the SpireKeystone finale relic!"
        );
    }

    #[test]
    fn act1_completion_pct_reaches_100_with_three_relics() {
        let pct = crate::save::compute_completion_pct(10, 10, 1, true, 0b11, crate::save::ACT1_RELIC_COUNT);
        assert_eq!(pct, 100, "Completing all of Act I with its 3 relics must reach 100%!");
    }

    /// Reusable scripted-input runner for fast headless QA checks.
    fn run_inputs(g: &mut CubeGame, script: &[(u16, usize)]) {
        for &(buttons, frames) in script {
            for _ in 0..frames {
                let _ = g.step_frame(InputState { buttons }, false, false);
            }
        }
    }

    #[test]
    fn qa_moat_walk_off_falls_damages_and_recovers_before_pit() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.player.px = 486.0;
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        let start_total = g.world.player.hp + g.world.player.soul_hp;

        let mut recovered = false;
        for _ in 0..60 {
            run_inputs(&mut g, &[(btn::RIGHT, 1)]);
            if g.world.player.hurt_timer > 0 {
                recovered = true;
                break;
            }
        }
        assert!(recovered, "Walking off R0 sheer moat must fall through open air and trigger recovery!");
        assert_eq!(g.world.player.hp + g.world.player.soul_hp, start_total - 1);
        assert!(g.world.player.hurt_timer >= 55);
        assert!(g.world.player.px < 460.0 && g.world.player.py <= 240.5);
    }

    #[test]
    fn qa_kicker_aim_preview_matches_live_trajectory_within_1px() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.world.fx.fade_alpha = 0;
        g.world.fx.fade_dir = 0;
        g.world.player.px = 436.0;
        g.world.player.py = 240.0;
        g.world.player.on_ground = true;
        g.world.player.aim_dx = 1.0;
        g.world.player.aim_dy = 0.0;
        let (preview, bounce) = g.simulate_aim_preview();
        assert!(bounce.is_some(), "Drawbridge kicker must trigger in aim preview!");

        g.world.player.slide_timer = 26;
        g.world.player.vx = 6.4;
        g.world.player.vy = 0.0;
        for (i, &(px, py, _)) in preview.iter().enumerate() {
            run_inputs(&mut g, &[(0, 2)]);
            let dx = (g.world.player.px - px).abs();
            let dy = ((g.world.player.py - 12.0) - py).abs();
            assert!(
                dx <= 1.0 && dy <= 1.0,
                "Kicker preview drifted from live at sample {i}: preview=({px:.1},{py:.1}) live=({:.1},{:.1})",
                g.world.player.px,
                g.world.player.py - 12.0
            );
        }
    }

    #[test]
    fn qa_aim_preview_includes_enemy_bounce_and_cleave() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        g.unlock_power("aim_launch");
        g.world.cur_room = g.room_by_key("first_kiln").unwrap();
        g.world.enemies.clear();
        g.world.player.px = 400.0;
        g.world.player.py = 320.0;
        g.world.player.on_ground = true;
        g.world.player.aim_dx = 1.0;
        g.world.player.aim_dy = 0.0;

        // Non-lethal KilnBrute (hp 7 > launch dmg 2) must show a bounce-back arc!
        g.world.enemies.push(crate::types::Enemy {
            kind: crate::rooms::EnemyKind::KilnBrute,
            x: 460.0,
            y: 320.0,
            vx: 0.0,
            vy: 0.0,
            hp: 7,
            max_hp: 7,
            alive: true,
            facing_right: false,
            timer: 0,
            telegraph: false,
            stagger: 0,
            hurt_flash: 0,
        });
        let (pts, bounce) = g.simulate_aim_preview();
        assert!(bounce.is_some(), "Aiming into a KilnBrute must predict a bounce!");
        assert!(
            pts.iter().any(|p| p.2 && p.0 < 450.0 && p.1 < 300.0),
            "KilnBrute bounce arc must rebound up-left!"
        );

        // Lethal AshHusk (hp 2 <= launch dmg 2) must cleave straight through without bouncing back!
        g.world.enemies[0].kind = crate::rooms::EnemyKind::AshHusk;
        g.world.enemies[0].hp = 2;
        g.world.enemies[0].max_hp = 2;
        let (pts_cleave, bounce_cleave) = g.simulate_aim_preview();
        assert!(bounce_cleave.is_none(), "Lethal AshHusk hit must cleave through without bouncing!");
        assert!(pts_cleave.iter().any(|p| p.0 > 480.0), "Cleave trajectory must continue past defeated enemy!");
    }

    #[test]
    fn qa_double_launch_power_and_camera_lookahead() {
        let mut g = CubeGame::new(48_000, 0);
        g.restart(0, true);
        assert_eq!(g.max_air_launches(), 1);
        g.grant_item(ItemId::QuicksilverGlaze);
        assert!(g.has_power("double_launch"));
        assert_eq!(g.max_air_launches(), 2);
        assert_eq!(g.world.player.air_launches_left, 2);

        g.grant_item(ItemId::RimeHeart);
        assert!(g.has_power("rime_shell"));

        // Camera look-ahead leads smoothly in velocity direction on open runway
        g.world.player.px = 360.0;
        g.world.player.py = 240.0;
        g.world.player.vx = 0.0;
        let cam_rest = g.world.cam_x;
        g.world.player.vx = 6.0;
        for _ in 0..8 {
            g.update_camera();
        }
        assert!(g.world.cam_x > cam_rest + 10.0, "Camera must lead ahead at high velocity!");
    }
}
