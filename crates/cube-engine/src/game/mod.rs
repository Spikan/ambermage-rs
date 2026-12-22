//! THE CUBE — Act I: The Ashen Belfry simulation core.
//! Pure-collision physics & movement with ZERO legacy wizard code:
//! - Hold `SLICK` (`L2 / Shift`): low-friction **Slick Mode** that preserves Dash, launch, and
//!   ramp momentum across floors and arcs!
//! - Quick-Tap `DASH / SLIDE` (`R2 / X`, `< 8f`): instant zero-slowdown **Ice Tackle** (`1 dmg`)
//! - Hold `DASH / SLIDE` (`>= 8f`): `0.25x` Bullet-Time **360° Aimed Launch** (`2 dmg`, bank shots, 1
//!   mid-air launch refreshed by ground, wall-cling, Tarnished Bells, and Censer Wisps!)
//! - Hold `SPIKES` (`C / Q / Right-Click / L1`): single-face triangular **Frost Spikes** (`SpikeFace`)
//!   that cling to sheer walls/ceilings, shatter Iron-Rime Barriers, and pierce shields (`+2 dmg`).

mod combat;
pub(crate) mod dialogue;
mod menus;
mod physics;
mod player;
mod persistence;

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
use crate::gfx::bake_vignette_lut;
use crate::items::{ItemId, Stats};
use crate::png_sheet::SpriteBank;
use crate::rooms::{EnemyKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{Enemy, InputDevice, Mode, Particle, Speaker, Transition, WorldState};
use crate::world::DoorSide;

pub(super) const GRAVITY: f32 = 0.36;
pub(super) const MAX_FALL: f32 = 7.4;
pub(super) const JUMP_VEL: f32 = -6.9;
pub(super) const WALK_SPD: f32 = 2.65;
pub(super) const SKATE_SPD: f32 = 4.25; // Upper push cap while holding Slick from rest
pub(super) const TACKLE_SPD: f32 = 5.4;
pub(super) const TACKLE_FRAMES: u8 = 14;
pub(super) const SLIDE_SPD: f32 = 6.4;
pub(super) const SLIDE_FRAMES: u8 = 26;
pub(super) const AIM_HOLD_THRESHOLD: u8 = 8;
pub(super) const HALF_W: f32 = 10.0;
pub(super) const CUBE_H: f32 = 24.0;

pub struct CubeGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
    pub sprites: SpriteBank,
    pub meta: MetaSave,
    pub meta_dirty: bool,
    pub should_quit: bool,
    pub fb: Vec<u32>,
    pub(crate) prev_room_fb: Vec<u32>,
    pub(crate) cur_room_fb: Vec<u32>,
    pub(crate) vignette_lut: Vec<u8>,
    pub(crate) transition: Option<Transition>,
    #[cfg(debug_assertions)]
    pub debug_overlay: bool,
}

impl CubeGame {
    pub fn new(sample_rate: u32, _seed: u64) -> Self {
        let mut g = Self {
            world: Self::init_world(Mode::Title),
            audio: ChiptuneEngine::new(sample_rate),
            sprites: SpriteBank::new(),
            meta: MetaSave::default(),
            meta_dirty: false,
            should_quit: false,
            fb: vec![0; SCREEN_W * SCREEN_H],
            prev_room_fb: vec![0; SCREEN_W * SCREEN_H],
            cur_room_fb: vec![0; SCREEN_W * SCREEN_H],
            vignette_lut: bake_vignette_lut(162),
            transition: None,
            #[cfg(debug_assertions)]
            debug_overlay: false,
        };
        g.enter_room(0, 74.0, 240.0, None);
        g
    }

    /// Player center X in high-res `960×540` canvas pixels (for 1:1 desktop/web mouse aiming!).
    pub fn player_screen_x(&self) -> f32 {
        (self.world.player.px - self.world.cam_x) * RENDER_SCALE
    }

    /// Player center Y in high-res `960×540` canvas pixels.
    pub fn player_screen_y(&self) -> f32 {
        (self.world.player.py - 12.0 - self.world.cam_y) * RENDER_SCALE
    }

    pub fn set_analog_aim(&mut self, ax: f32, ay: f32) {
        let mag = (ax * ax + ay * ay).sqrt();
        if mag > 0.22 {
            self.world.input.analog_x = ax / mag;
            self.world.input.analog_y = ay / mag;
        } else {
            self.world.input.analog_x = 0.0;
            self.world.input.analog_y = 0.0;
        }
    }

    pub fn set_input_device(&mut self, device: InputDevice) {
        self.world.input.input_device = device;
        if device != InputDevice::KeyboardMouse {
            self.world.input.mouse_visible = false;
        }
    }

    pub fn set_mouse_pos(&mut self, sx: f32, sy: f32, visible: bool) {
        self.world.input.mouse_x = sx.clamp(0.0, (SCREEN_W - 1) as f32);
        self.world.input.mouse_y = sy.clamp(0.0, (SCREEN_H - 1) as f32);
        self.world.input.mouse_visible = visible;
    }

    /// Queue a menu scroll wheel tick (`dy < 0` moves up, `dy > 0` moves down).

    pub(crate) fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
    }

    pub(crate) fn is_door_link_closed(&self, door: &crate::world::DoorLink) -> bool {
        door.gate_flag
            .map(|flag_id| (self.world.progress.gates_open & (1u8 << flag_id)) == 0)
            .unwrap_or(false)
    }

    pub(crate) fn is_door_gated_closed(&self, room_idx: usize, side: DoorSide) -> bool {
        self.world.rooms[room_idx]
            .doors
            .iter()
            .any(|d| d.side == side && self.is_door_link_closed(d))
    }

    /// Look up a room's runtime index by its stable `WorldRoom::key`.
    pub fn room_by_key(&self, key: &str) -> Option<usize> {
        self.world.rooms.iter().position(|r| r.key == key)
    }

    pub(super) fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let r = &self.world.rooms[self.world.cur_room];
        if ty >= r.h as i32 {
            return RoomTile::Air;
        }
        if tx < 0 || ty < 0 || tx >= r.w as i32 {
            return RoomTile::Solid;
        }
        r.tiles[ty as usize * r.w + tx as usize]
    }

    pub(super) fn update_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
        let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
        let lead_x = (self.world.player.vx * 11.0).clamp(-56.0, 56.0);
        let lead_y = (self.world.player.vy * 4.0).clamp(-20.0, 26.0);
        let target_x = (self.world.player.px + lead_x - WORLD_W * 0.5).clamp(0.0, max_cx);
        let target_y = (self.world.player.py + lead_y - WORLD_H * 0.56).clamp(0.0, max_cy);
        self.world.cam_x += (target_x - self.world.cam_x) * 0.16;
        self.world.cam_y += (target_y - self.world.cam_y) * 0.16;
        self.world.cam_x = self.world.cam_x.clamp(0.0, max_cx);
        self.world.cam_y = self.world.cam_y.clamp(0.0, max_cy);
    }

    pub(crate) fn enter_room(
        &mut self,
        room_idx: usize,
        sx: f32,
        sy: f32,
        trans_dir: Option<(i32, i32)>,
    ) {
        if let Some((dx, dy)) = trans_dir {
            self.render_room_into_prev();
            self.transition = Some(Transition { dx, dy, frame: 0 });
        }
        self.world.cur_room = room_idx;
        self.world.player.px = sx;
        self.world.player.py = sy;
        self.world.fx.room_grace = 14;
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.fx.afterimages.clear();
        self.world.fx.shockwaves.clear();
        self.world.enemies.clear();
        self.world.player.clinging_wall = 0;
        self.world.player.hold_charge = 0;
        self.world.player.aiming = false;
        self.world.player.air_launches_left = self.max_air_launches();
        {
            let r = &self.world.rooms[room_idx];
            let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
            let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
            self.world.cam_x = (sx - WORLD_W * 0.5).clamp(0.0, max_cx);
            self.world.cam_y = (sy - WORLD_H * 0.56).clamp(0.0, max_cy);
        }

        // Spawn Yellow Circle sightline arcs over key slope jumps & kickers!
        let coin_arc: &[(f32, f32)] = match self.world.rooms[room_idx].key {
            "frost_causeway" => &[
                (516.0, 178.0), (548.0, 152.0), (582.0, 146.0), (616.0, 156.0), (648.0, 178.0),
            ],
            "silent_narthex" => &[
                (296.0, 290.0), (324.0, 276.0), (352.0, 290.0),
            ],
            "bell_rope_nave" => &[
                (212.0, 286.0), (244.0, 260.0), (280.0, 254.0), (316.0, 268.0),
                (712.0, 248.0), (712.0, 212.0), (712.0, 176.0), (712.0, 140.0),
            ],
            "soot_cistern" => &[
                (492.0, 350.0), (456.0, 326.0), (420.0, 320.0), (384.0, 336.0),
            ],
            _ => &[],
        };
        for &(cx, cy) in coin_arc {
            self.world.pickups.push(crate::types::Pickup {
                kind: crate::types::PickupKind::Coin,
                x: cx,
                y: cy,
                vx: 0.0,
                vy: 0.0,
                life: 36_000,
            });
        }

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        let b_bit = 1u8 << ((room.biome.saturating_sub(1)) % 5);
        if self.world.mode == Mode::Playing && (self.world.progress.biomes_discovered & b_bit) == 0 {
            self.world.progress.biomes_discovered |= b_bit;
            self.world.fx.biome_card = Some((room.biome, 165));
            self.world.fx.room_toast = 0;
        } else {
            self.world.fx.room_toast = if room.id == 0 { 0 } else { 90 };
        }

        let boss_done = room
            .boss_id
            .map(|bid| (self.world.progress.bosses_defeated & (1u8 << bid)) != 0)
            .unwrap_or(false);
        let is_boss_live = room.kind == RoomKind::Boss && !boss_done;
        if is_boss_live {
            room.cleared = false;
            self.world.fx.boss_drop_timer = 52;
        } else {
            self.world.fx.boss_drop_timer = 0;
        }

        if !room.cleared {
            for (ei, sp) in room.spawns.iter().enumerate() {
                let hp = match sp.kind {
                    EnemyKind::AshHusk => 2,
                    EnemyKind::CenserWisp => 2,
                    EnemyKind::ShieldAcolyte => 4,
                    EnemyKind::KilnBrute => 7,
                    EnemyKind::KilnWarden => 28,
                };
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: if is_boss_live && sp.kind == EnemyKind::KilnWarden {
                        -36.0
                    } else {
                        sp.y
                    },
                    vx: if ei % 2 == 0 { -0.65 } else { 0.65 },
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    facing_right: sx >= sp.x,
                    timer: (ei as u16 * 29) % 70,
                    telegraph: false,
                    hurt_flash: 0,
                    stagger: 0,
                });
            }
        }
    }

    pub fn grant_item(&mut self, item: ItemId) {
        if self.world.progress.items.contains(&item) {
            return;
        }
        self.world.progress.items.push(item);
        let prev_max = self.world.progress.stats.max_hp;
        self.world.progress.stats = Stats::from_items(&self.world.progress.items);
        if item == ItemId::RimeHeart {
            self.world.player.hp = self.world.progress.stats.max_hp;
            self.unlock_power("rime_shell");
        } else if item == ItemId::QuicksilverGlaze {
            self.unlock_power("double_launch");
            self.world.player.air_launches_left = self.max_air_launches();
        } else if item == ItemId::IroncladRime {
            self.world.player.soul_hp = (self.world.player.soul_hp + 2).min(6);
        } else if self.world.progress.stats.max_hp > prev_max {
            self.world.player.hp =
                (self.world.player.hp + (self.world.progress.stats.max_hp - prev_max)).min(self.world.progress.stats.max_hp);
        }
        if item == ItemId::SpireKeystone {
            self.meta.wins = self.meta.wins.saturating_add(1);
            self.world.mode = Mode::Won;
            self.audio.trigger(Sfx::BossWin);
        } else {
            self.audio.trigger(Sfx::ItemGet);
            self.world
                .fx.banner
                .push_or_replace(item.name().into(), item.desc().into(), item.color(), 165);
        }
        self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, item.color(), 22);
        self.sync_save();
    }

    pub(super) fn reset_regular_enemies_on_rest(&mut self) {
        for r in &mut self.world.rooms {
            if !matches!(
                r.kind,
                RoomKind::Boss | RoomKind::Start | RoomKind::Shop | RoomKind::Treasure
            ) {
                r.cleared = false;
            }
        }
    }


    pub fn step_frame(
        &mut self,
        input: InputState,
        slide_held: bool,
        spikes_held: bool,
    ) -> Vec<i16> {
        let biome = self.world.rooms[self.world.cur_room].biome;

        if self.world.fx.fade_dir != 0 {
            self.world.fx.fade_alpha =
                (self.world.fx.fade_alpha + self.world.fx.fade_dir as i32 * 16).clamp(0, 256);
            if self.world.fx.fade_dir > 0 && self.world.fx.fade_alpha >= 256 {
                if self.world.menu.pending_start_new {
                    self.world.menu.pending_start_new = false;
                    let prev_wins = self.meta.wins;
                    self.meta = MetaSave {
                        wins: prev_wins,
                        ..MetaSave::default()
                    };
                    self.meta_dirty = true;
                    self.restart(0, true);
                    self.world.fx.fade_alpha = 256;
                    self.world.fx.fade_dir = -1;
                    self.sync_save();
                } else if self.world.menu.pending_continue {
                    self.world.menu.pending_continue = false;
                    self.continue_from_save();
                } else {
                    self.world.fx.fade_dir = -1;
                }
            } else if self.world.fx.fade_dir < 0 && self.world.fx.fade_alpha <= 0 {
                self.world.fx.fade_dir = 0;
            }
        }

        if let Some(ref mut tr) = self.transition {
            tr.frame += 1;
            if tr.frame >= crate::render::TRANS_FRAMES {
                self.transition = None;
            }
            return self.audio.step_frame_stereo_floor(true, false, biome);
        }

        let b = input.buttons;
        let jump_now = (b & btn::JUMP) != 0;
        let slide_btn = (b & btn::SLIDE) != 0;
        let up_now = (b & btn::UP) != 0;
        let down_now = (b & btn::DOWN) != 0;
        let left_now = (b & btn::LEFT) != 0;
        let right_now = (b & btn::RIGHT) != 0;
        let pause_now = (b & btn::PAUSE) != 0;
        let map_now = (b & btn::MAP) != 0;
        let cancel_now = (b & btn::CANCEL) != 0;
        let escape_now = (b & btn::ESCAPE) != 0;
        let slick_now = (b & btn::SLICK) != 0;
        let slide_now = slide_held || slide_btn;

        let jump_edge = jump_now && !self.world.input.prev_a;
        let slide_edge = slide_now && !self.world.input.prev_b;
        let up_edge = up_now && !self.world.input.prev_up;
        let down_edge = down_now && !self.world.input.prev_down;
        let pause_edge = pause_now && !self.world.input.prev_start;
        let map_edge = map_now && !self.world.input.prev_map;
        let cancel_edge = cancel_now && !self.world.input.prev_cancel;
        let escape_edge = escape_now && !self.world.input.prev_escape;

        self.world.input.prev_a = jump_now;
        self.world.input.prev_b = slide_now;
        self.world.input.prev_c = spikes_held;
        self.world.input.prev_up = up_now;
        self.world.input.prev_down = down_now;
        self.world.input.prev_left = left_now;
        self.world.input.prev_right = right_now;
        self.world.input.prev_start = pause_now;
        self.world.input.prev_map = map_now;
        self.world.input.prev_cancel = cancel_now;
        self.world.input.prev_escape = escape_now;

        let in_boss = self.room_boss_locked();

        // Active dialogue box
        if let Some(audio) = self.step_active_dialogue(jump_edge, pause_edge, slide_edge, in_boss, biome) {
            return audio;
        }

        // Menus
        let wheel = self.world.menu.pending_wheel;
        self.world.menu.pending_wheel = 0;
        let m_confirm = self.world.menu.pending_menu_confirm;
        self.world.menu.pending_menu_confirm = false;
        let m_cancel = self.world.menu.pending_menu_cancel;
        self.world.menu.pending_menu_cancel = false;
        let up_edge = up_edge || wheel < 0;
        let down_edge = down_edge || wheel > 0;
        let menu_ok = jump_edge || pause_edge || m_confirm;
        let menu_back = slide_edge || cancel_edge || escape_edge || m_cancel;

        if let Some(audio) = self.step_menu_mode(menus::MenuFrameInput {
            up_edge,
            down_edge,
            jump_edge,
            slide_edge,
            pause_edge,
            map_edge,
            cancel_edge,
            escape_edge,
            m_confirm,
            m_cancel,
            menu_ok,
            menu_back,
            biome,
        }) {
            return audio;
        }

        // --- Playing Tick ---
        self.world.tick = self.world.tick.wrapping_add(1);
        self.world.run_ticks = self.world.run_ticks.wrapping_add(1);
        self.world.fx.room_grace = self.world.fx.room_grace.saturating_sub(1);
        self.world.fx.room_toast = self.world.fx.room_toast.saturating_sub(1);
        self.world.player.shade_glint = self.world.player.shade_glint.saturating_sub(1);
        self.world.player.enemy_hit_cd = self.world.player.enemy_hit_cd.saturating_sub(1);
        self.world.player.wall_hit_cd = self.world.player.wall_hit_cd.saturating_sub(1);
        self.world.player.tap_window = self.world.player.tap_window.saturating_sub(1);
        self.world.player.skid_timer = self.world.player.skid_timer.saturating_sub(1);
        self.world.player.squash *= 0.80;
        if self.world.fx.shake > 0 {
            self.world.fx.shake -= 1;
        }
        if let Some((_, _, _, ref mut f)) = self.world.fx.banner {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.fx.banner = None;
            }
        }
        if let Some((_, ref mut f)) = self.world.fx.biome_card {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.fx.biome_card = None;
            }
        }
        if self.world.fx.hitstop > 0 {
            self.world.fx.hitstop -= 1;
            self.update_particles();
            return self.audio.step_frame_stereo_floor(true, in_boss, biome);
        }

        // Boss 1 (`The Kiln Warden`) drop-in + third-person Cube intro
        if self.world.fx.boss_drop_timer > 0 {
            self.world.fx.boss_drop_timer -= 1;
            let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
            let mut slammed = None;
            if let Some(boss) = self
                .world
                .enemies
                .iter_mut()
                .find(|e| e.kind == EnemyKind::KilnWarden)
            {
                if boss.y < floor_y {
                    boss.y = (boss.y + 9.0).min(floor_y);
                    if boss.y >= floor_y {
                        slammed = Some(boss.x);
                    }
                }
            }
            if let Some(bx) = slammed {
                self.world.fx.shake = 10;
                self.world.fx.shockwaves.push((bx, floor_y - 4.0, 18, 0xFF8838));
                self.spawn_burst(bx, floor_y - 2.0, 0xFFB07A, 20);
                self.audio.trigger(Sfx::Shatter);
            }
            if self.world.fx.boss_drop_timer == 0 && (self.world.progress.seen_flags & (1 << 11)) == 0 {
                self.world.progress.seen_flags |= 1 << 11;
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Enemy picture of a big furnace guy inbound? Definitely an Ashton prank, yeah.".into(),
                        "Um, The Cube can see the cameras behind those pillars, yeah?".into(),
                        "Okay Ashton, come on out! Sliding anyway, uh yeah.".into(),
                    ],
                );
            }
            return self.audio.step_frame_stereo_floor(true, true, biome);
        }

        if self.world.player.hurt_timer > 0 {
            self.world.player.hurt_timer -= 1;
        }
        if self.world.player.slide_cd > 0 {
            self.world.player.slide_cd -= 1;
        }
        if self.world.player.on_ground {
            self.world.player.coyote = 7;
            self.world.player.air_launches_left = self.max_air_launches();
        } else if self.world.player.clinging_wall != 0 {
            self.world.player.air_launches_left = self.max_air_launches();
        } else if self.world.player.coyote > 0 {
            self.world.player.coyote -= 1;
        }
        if jump_edge {
            self.world.player.jump_buf = 8;
        } else if self.world.player.jump_buf > 0 {
            self.world.player.jump_buf -= 1;
        }

        if left_now || right_now {
            self.world.progress.seen_flags |= 1 << 12;
        }

        self.step_slick_mode(slick_now);

        // --- SINGLE-FACE TRIANGULAR FROST SPIKES ---
        self.step_spikes_and_aim(
            spikes_held,
            slide_edge,
            slide_now,
            cancel_edge,
            left_now,
            right_now,
            up_now,
            down_now,
        );

        let slow_step = !self.world.player.aiming || (self.world.tick % 4) == 0;

        self.step_horizontal_and_jump(left_now, right_now, jump_now, slick_now, slow_step);

        // --- Move + Collisions ---
        if slow_step && self.world.player.clinging_wall == 0 {
            let was_ground = self.world.player.on_ground;
            let fall_v = self.world.player.vy;
            let prev_y = self.world.player.py;
            self.world.player.px += self.world.player.vx;
            self.world.player.py += self.world.player.vy;
            self.world.player.on_ground = false;
            // Reflect off 45-degree Ice Prisms & launch off Ice Kickers BEFORE wall/ceiling collision!
            if !self.check_prism_reflect() && !self.check_ice_kicker() {
                self.resolve_x();
                let block_down_drop = self.is_door_gated_closed(self.world.cur_room, DoorSide::Down);
                self.resolve_y(prev_y, down_now && !block_down_drop);
                let slope_tile = self.resolve_slope(was_ground);
                let target_angle = match slope_tile {
                    Some(RoomTile::SlopeUpLeft) => std::f32::consts::FRAC_PI_4,
                    Some(RoomTile::SlopeUpRight) => -std::f32::consts::FRAC_PI_4,
                    _ if !self.world.player.on_ground && self.world.player.vx.abs() > 2.8 => {
                        let dir = self.world.player.vx.signum();
                        ((self.world.player.vy / 10.0) * dir * 0.24).clamp(-0.24, 0.24)
                    }
                    _ => 0.0,
                };
                if self.world.player.spin_timer > 0 {
                    self.world.player.spin_timer -= 1;
                    self.world.player.visual_angle += self.world.player.vx.signum() * 0.48;
                } else {
                    self.world.player.visual_angle += (target_angle - self.world.player.visual_angle) * 0.24;
                    if self.world.player.visual_angle.abs() < 0.01 && target_angle == 0.0 {
                        self.world.player.visual_angle = 0.0;
                    }
                }
            }
            if !was_ground && self.world.player.on_ground && fall_v > 2.2 {
                self.world.player.squash = -0.32;
                self.spawn_dust(self.world.player.px, self.world.player.py, 0.0, 4);
                self.audio.trigger(Sfx::Land);
            }
        }

        // Act I memory trigger: The Cube remembers 360° Aimed Launch near the end of R01!
        if self.world.rooms[self.world.cur_room].key == "silent_narthex"
            && self.world.player.px >= 600.0
            && !self.has_power("aim_launch")
            && self.world.dialogue.is_none()
        {
            self.unlock_power("aim_launch");
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x9DEFFF, 16);
            self.audio.trigger(Sfx::SpikesOut);
            self.start_dialogue(
                Speaker::Cube,
                vec![
                    "Whoa, wait... The Cube just remembered an Ice Cube Power, yeah?".into(),
                    "Hold Dash to slow time and launch any direction, uh yeah.".into(),
                ],
            );
        }

        self.update_closed_gates();
        self.update_bumpers();
        self.update_rime_barriers();
        self.update_urns_and_levers();
        self.update_camera();

        if !self.room_boss_locked() && self.world.fx.room_grace == 0 {
            self.check_doors(down_now);
        }

        let room_bottom = (self.world.rooms[self.world.cur_room].h as f32) * 16.0;
        if self.world.player.py > room_bottom + 16.0 {
            self.handle_pit_fall();
        }

        // Allow UP interactions while standing or running/auto-skating on the ground (never mid-air/knockback!)
        if up_edge
            && self.world.player.on_ground
            && !self.world.player.aiming
            && self.world.player.slide_timer == 0
            && self.world.player.hurt_timer == 0
            && self.world.player.vy.abs() < 0.25
        {
            if self.world.player.skating {
                self.world.player.skating = false;
                self.world.player.vx *= 0.25;
            }
            self.try_interact();
        }

        if slow_step {
            self.update_enemies();
            self.update_projectiles();
        }
        self.update_pickups();
        self.update_particles();
        self.world.fx.dmg_pops.retain_mut(|d| {
            d.y -= 0.45;
            if d.life > 1 {
                d.life -= 1;
                true
            } else {
                false
            }
        });
        self.world
            .fx.afterimages
            .retain_mut(|a| if a.2 > 1 { a.2 -= 1; true } else { false });
        self.world
            .fx.shockwaves
            .retain_mut(|s| if s.2 > 1 { s.2 -= 1; true } else { false });

        self.check_room_clear_and_boss_unlock();

        self.audio.step_frame_stereo_floor(true, in_boss, biome)
    }


    fn check_room_clear_and_boss_unlock(&mut self) {
        let cur = self.world.cur_room;
        if self.world.rooms[cur].cleared || !self.world.enemies.iter().all(|e| !e.alive) {
            return;
        }
        self.world.rooms[cur].cleared = true;
        if let Some(bid) = self.world.rooms[cur].boss_id {
            self.world.progress.bosses_defeated |= 1u8 << bid;
            if bid == 0 && !self.world.progress.spikes_unlocked {
                self.world.progress.spikes_unlocked = true;
                self.world.progress.gates_open |= 1u8 << 1; // Unlock the Cooling Flue exits!
                self.world.fx.banner.push_or_replace(
                    "Frost Spikes Unlocked".into(),
                    "Cooling Flue Open · Hold C / Right-Click: Wall Cling".into(),
                    0x7CF3FF,
                    215,
                );
                self.audio.trigger(Sfx::BossWin);
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Whoa... pointy frost triangles? Coming right out of The Cube's side?".into(),
                        "Hold C to stick to sheer walls and smash frozen iron, uh yeah?".into(),
                    ],
                );
            }
            self.sync_save();
        } else {
            self.audio.trigger(Sfx::ItemGet);
        }
    }


    fn handle_pit_fall(&mut self) {
        let room_key = self.world.rooms[self.world.cur_room].key;
        // Always charge 1 point of damage on a sheer pit fall (even during brief prior i-frames).
        self.world.player.hurt_timer = 0;
        self.hurt_player_dmg(1);
        if self.world.mode == Mode::Dead {
            return;
        }
        self.world.player.vx = 0.0;
        self.world.player.vy = 0.0;
        self.world.player.slide_timer = 0;
        self.world.player.aiming = false;
        self.world.player.hold_charge = 0;
        self.world.player.skating = false;
        self.world.player.clinging_wall = 0;
        self.world.player.on_ground = true;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.hurt_timer = 60;
        if room_key == "frost_causeway" {
            self.world.player.px = 416.0;
            self.world.player.py = 240.0;
            self.world.fx.fade_alpha = 180;
            self.world.fx.fade_dir = -1;
            self.spawn_dust(416.0, 240.0, 0.0, 6);
            if (self.world.progress.seen_flags & (1 << 14)) == 0 {
                self.world.progress.seen_flags |= 1 << 14;
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Whoa, sheer drop! Um, hold Slick and slide into that ramp, yeah?".into(),
                        "Build up speed first and let the wood ramp launch The Cube, uh yeah.".into(),
                    ],
                );
            }
        } else {
            let sh = self.world.progress.shrine_room;
            let (sx, sy) = Self::shrine_spawn_in(&self.world.rooms, sh);
            self.world.fx.fade_alpha = 200;
            self.world.fx.fade_dir = -1;
            self.enter_room(sh, sx, sy, None);
        }
    }

    pub(super) fn spawn_dust(&mut self, x: f32, y: f32, dir: f32, count: usize) {
        for i in 0..count {
            let spread = if dir == 0.0 {
                if i % 2 == 0 {
                    -1.0
                } else {
                    1.0
                }
            } else {
                dir
            };
            self.world.fx.particles.push(Particle {
                x: x + spread * 3.0,
                y: y - 1.5,
                vx: spread * (0.55 + i as f32 * 0.25),
                vy: -0.6 - (i as f32 % 3.0) * 0.25,
                color: if i % 2 == 0 { 0xD8F8FF } else { 0x62B8D4 },
                life: 10 + i as u16 * 2,
                size: 3,
            });
        }
    }

    pub(super) fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang =
                (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.55;
            self.world.fx.particles.push(Particle {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - 0.8,
                color,
                life: 14 + (i as u16 % 12),
                size: if i % 3 == 0 { 3 } else { 2 },
            });
        }
    }

    pub(super) fn update_particles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.fx.particles.len());
        for mut pt in std::mem::take(&mut self.world.fx.particles) {
            pt.x += pt.vx;
            pt.y += pt.vy;
            pt.vy += 0.14;
            if pt.life > 1 {
                pt.life -= 1;
                keep.push(pt);
            }
        }
        self.world.fx.particles = keep;
    }

    #[cfg(debug_assertions)]
    pub fn debug_cycle_room(&mut self, delta: isize) {
        let len = self.world.rooms.len() as isize;
        if len == 0 {
            return;
        }
        let next = (self.world.cur_room as isize + delta).rem_euclid(len) as usize;
        let (sx, sy) = self.world.rooms[next]
            .shrine
            .unwrap_or(((self.world.rooms[next].w as f32) * 8.0, (self.world.rooms[next].h as f32) * 8.0));
        self.world.mode = Mode::Playing;
        self.world.dialogue = None;
        self.world.fx.fade_alpha = 0;
        self.world.fx.fade_dir = 0;
        self.enter_room(next, sx, sy, None);
    }

    #[cfg(debug_assertions)]
    pub fn debug_toggle_spikes(&mut self) {
        self.world.progress.spikes_unlocked = !self.world.progress.spikes_unlocked;
        let state = if self.world.progress.spikes_unlocked { "ON" } else { "OFF" };
        self.world.fx.banner = Some((
            "DEBUG: Frost Spikes".into(),
            format!("Unlocked: {state}"),
            0x7CF3FF,
            80,
        ));
    }

    #[cfg(debug_assertions)]
    pub fn debug_toggle_overlay(&mut self) {
        self.debug_overlay = !self.debug_overlay;
    }
}

pub(super) trait BannerExt {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16);
}
impl BannerExt for Option<(String, String, u32, u16)> {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16) {
        *self = Some((t1, t2, col, frames));
    }
}
