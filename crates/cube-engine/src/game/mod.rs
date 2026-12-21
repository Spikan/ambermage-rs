//! THE CUBE — Act I: The Ashen Belfry simulation core.
//! Pure-collision physics & movement with ZERO legacy wizard code:
//! - Double-Tap `Left / Right`: crisp **Ice-Skate Glide** (`~1.6x` walk speed) carrying momentum
//!   into soaring long-jumps, with frost shavings and turn-skid puffs!
//! - Quick-Tap `SLIDE` (`< 8f`): instant zero-slowdown **Ice Tackle** (`1 dmg`)
//! - Hold `SLIDE` (`>= 8f`): `0.25x` Bullet-Time **360° Aimed Launch** (`2 dmg`, bank shots, 1
//!   mid-air launch refreshed by ground, wall-cling, Tarnished Bells, and Censer Wisps!)
//! - Hold `SPIKES` (`C / Q / Right-Click / L1`): single-face triangular **Frost Spikes** (`SpikeFace`)
//!   that cling to sheer walls/ceilings, shatter Iron-Rime Barriers, and pierce shields (`+2 dmg`).

mod combat;
mod dialogue;
mod menus;
mod physics;

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
use crate::gfx::bake_vignette_lut;
use crate::items::{ItemId, Stats};
use crate::ldtk::apply_ldtk_overrides;
use crate::png_sheet::SpriteBank;
use crate::rooms::{EnemyKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{
    Enemy, FxState, InputDevice, InputTracker, MenuState, Mode, Particle, PlayerState,
    ProgressState, Speaker, SpikeFace, Transition, WorldState,
};
use crate::world::{build_world, DoorSide};

pub(super) const GRAVITY: f32 = 0.36;
pub(super) const MAX_FALL: f32 = 7.4;
pub(super) const JUMP_VEL: f32 = -6.9;
pub(super) const WALK_SPD: f32 = 2.65;
pub(super) const SKATE_SPD: f32 = 4.25; // ~1.6x walk speed on double-tap Left/Right!
pub(super) const DOUBLE_TAP_WINDOW: u8 = 16;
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

    /// Hot-reload Act I room tiles & entities from an LDtk 1.5.3 JSON string.
    pub fn load_ldtk_json(&mut self, json: &str) -> Result<usize, String> {
        let n = apply_ldtk_overrides(&mut self.world.rooms, json)?;
        let broken_mask = self.world.progress.broken_crystals_mask;
        for r in &mut self.world.rooms {
            for b in &mut r.barriers {
                if b.id < 32 && (broken_mask & (1u32 << b.id)) != 0 {
                    b.broken = true;
                }
            }
        }
        let cur = self.world.cur_room;
        let (px, py) = (self.world.player.px, self.world.player.py);
        self.enter_room(cur, px, py, None);
        Ok(n)
    }

    /// Update mouse cursor position in `480×270` logical canvas coordinates.
    pub fn set_mouse_pos(&mut self, sx: f32, sy: f32, visible: bool) {
        self.world.input.mouse_x = sx.clamp(0.0, (SCREEN_W - 1) as f32);
        self.world.input.mouse_y = sy.clamp(0.0, (SCREEN_H - 1) as f32);
        self.world.input.mouse_visible = visible;
    }

    /// Queue a menu scroll wheel tick (`dy < 0` moves up, `dy > 0` moves down).

    pub fn load_meta(&mut self, encoded: &str) {
        self.meta = MetaSave::decode(encoded);
    }

    pub fn export_meta(&self) -> String {
        self.meta.encode()
    }

    /// Flush live progress into `MetaSave` before closing the app or web tab.
    pub fn flush_save(&mut self) {
        if self.meta.has_save
            && !matches!(
                self.world.mode,
                Mode::Title | Mode::ConfirmOverwrite | Mode::DashTutorial
            )
        {
            self.sync_save();
        }
    }

    pub fn take_meta_dirty(&mut self) -> bool {
        let d = self.meta_dirty;
        self.meta_dirty = false;
        d
    }

    pub fn restart(&mut self, _seed: u64, start_playing: bool) {
        self.world = Self::init_world(if start_playing {
            Mode::Playing
        } else {
            Mode::Title
        });
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(0, 74.0, 240.0, None);
        if start_playing {
            self.world.fx.fade_alpha = 256;
            self.world.fx.fade_dir = -1;
            self.world.progress.biomes_discovered = 1;
            self.world.fx.biome_card = Some((1, 165));
            self.world.fx.room_toast = 0;
        }
    }

    pub fn continue_from_save(&mut self) {
        if !self.meta.has_save {
            self.restart(0, true);
            return;
        }
        let mut w = Self::init_world(Mode::Playing);
        w.progress.shrine_room = (self.meta.shrine_room as usize).min(w.rooms.len().saturating_sub(1));
        w.progress.shop_bought = self.meta.shop_bought;
        w.progress.gates_open = self.meta.gates_open;
        w.progress.broken_crystals_mask = self.meta.broken_crystals_mask;
        w.progress.spikes_unlocked = self.meta.spikes_unlocked;
        w.progress.bosses_defeated = self.meta.bosses_defeated;
        w.progress.gold = self.meta.gold;
        w.progress.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.progress.biomes_discovered = self.meta.biomes_discovered;
        w.progress.seen_flags = self.meta.seen_flags;
        w.progress.ashton_seen = self.meta.ashton_seen;
        w.progress.items = self.meta.items_vec();
        w.progress.stats = Stats::from_items(&w.progress.items);
        w.player.hp = w.progress.stats.max_hp;
        w.player.soul_hp = w.progress.stats.base_armor.min(6);
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
            for b in &mut r.barriers {
                if (w.progress.broken_crystals_mask & (1u32 << b.id)) != 0 {
                    b.broken = true;
                }
            }
            for p in &mut r.pedestals {
                if let Some(sb) = p.shop_bit {
                    if (w.progress.shop_bought & (1u8 << sb)) != 0 {
                        p.taken = true;
                    }
                } else if p.price == 0 && (self.meta.taken_rooms_mask & (1u32 << i)) != 0 {
                    p.taken = true;
                }
            }
            if let Some(bid) = r.boss_id {
                if (w.progress.bosses_defeated & (1u8 << bid)) != 0 {
                    r.cleared = true;
                }
            }
        }
        let spawn_room = w.progress.shrine_room;
        let (sx, sy) = w.rooms[spawn_room].shrine.unwrap_or((74.0, 240.0));
        self.world = w;
        self.world.fx.fade_alpha = 256;
        self.world.fx.fade_dir = -1;
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(spawn_room, sx, sy, None);
    }

    pub(crate) fn sync_save(&mut self) {
        self.meta.has_save = true;
        self.meta.shrine_room = self.world.progress.shrine_room as u32;
        self.meta.shop_bought = self.world.progress.shop_bought;
        self.meta.gates_open = self.world.progress.gates_open;
        self.meta.broken_crystals_mask = self.world.progress.broken_crystals_mask;
        self.meta.spikes_unlocked = self.world.progress.spikes_unlocked;
        self.meta.bosses_defeated = self.world.progress.bosses_defeated;
        self.meta.gold = self.world.progress.gold;
        self.meta.deaths = self.world.progress.deaths;
        self.meta.run_ticks = self.world.run_ticks;
        self.meta.biomes_discovered = self.world.progress.biomes_discovered;
        self.meta.seen_flags = self.world.progress.seen_flags;
        self.meta.ashton_seen = self.world.progress.ashton_seen;
        let mut vis = 0u32;
        let mut taken = 0u32;
        for (i, r) in self.world.rooms.iter().enumerate() {
            if r.visited {
                vis |= 1u32 << i;
            }
            let free_peds: Vec<_> = r.pedestals.iter().filter(|p| p.price == 0).collect();
            if !free_peds.is_empty() && free_peds.iter().all(|p| p.taken) {
                taken |= 1u32 << i;
            }
        }
        self.meta.visited_mask = vis;
        self.meta.taken_rooms_mask = taken;
        self.meta.items_mask = 0;
        for &it in &self.world.progress.items {
            self.meta.mark_item(it);
        }
        self.meta_dirty = true;
    }

    fn init_world(mode: Mode) -> WorldState {
        let rooms = build_world();
        let stats = Stats::from_items(&[]);
        WorldState {
            mode,
            tick: 0,
            run_ticks: 0,
            rooms,
            cur_room: 0,
            cam_x: 0.0,
            cam_y: 0.0,
            dialogue: None,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            player: PlayerState {
                px: 74.0,
                py: 240.0,
                vx: 0.0,
                vy: 0.0,
                facing_right: true,
                on_ground: true,
                coyote: 0,
                jump_buf: 0,
                hurt_timer: 0,
                hp: stats.max_hp,
                soul_hp: 0,
                spikes_out: false,
                spike_face: SpikeFace::Right,
                clinging_wall: 0,
                skating: false,
                last_tap_dir: 0,
                tap_window: 0,
                skid_timer: 0,
                slide_timer: 0,
                is_heavy_launch: false,
                slide_cd: 0,
                hold_charge: 0,
                aiming: false,
                aim_dx: 1.0,
                aim_dy: 0.0,
                aim_ticks: 0,
                air_launches_left: 1,
                bell_pitch_step: 0,
                run_ticks_dir: 0,
                squash: 0.0,
                shade_glint: 0,
                enemy_hit_cd: 0,
                wall_hit_cd: 0,
            },
            progress: ProgressState {
                shrine_room: 0,
                shop_bought: 0,
                gates_open: 0,
                broken_crystals_mask: 0,
                spikes_unlocked: false,
                bosses_defeated: 0,
                seen_flags: 0,
                ashton_seen: 0,
                biomes_discovered: 0,
                deaths: 0,
                gold: 0,
                items: Vec::new(),
                stats,
            },
            menu: MenuState {
                title_cursor: 0,
                pause_cursor: 0,
                overwrite_cursor: 0,
                show_controls: false,
                tutorial_tick: 0,
                pending_wheel: 0,
                pending_menu_confirm: false,
                pending_menu_cancel: false,
                pending_start_new: false,
                pending_continue: false,
            },
            input: InputTracker {
                prev_a: false,
                prev_b: false,
                prev_c: false,
                prev_up: false,
                prev_down: false,
                prev_left: false,
                prev_right: false,
                prev_start: false,
                prev_map: false,
                prev_cancel: false,
                prev_escape: false,
                input_device: InputDevice::default(),
                analog_x: 0.0,
                analog_y: 0.0,
                mouse_x: 240.0,
                mouse_y: 135.0,
                mouse_visible: false,
            },
            fx: FxState {
                particles: Vec::new(),
                dmg_pops: Vec::new(),
                afterimages: Vec::new(),
                shockwaves: Vec::new(),
                banner: None,
                biome_card: None,
                room_toast: 0,
                hitstop: 0,
                shake: 0,
                fade_alpha: 0,
                fade_dir: 0,
                boss_drop_timer: 0,
                room_grace: 0,
            },
        }
    }

    pub(crate) fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
    }

    pub(crate) fn is_door_gated_closed(&self, room_idx: usize, side: DoorSide) -> bool {
        self.world.rooms[room_idx]
            .gates
            .iter()
            .any(|g| g.side == side && (self.world.progress.gates_open & (1u8 << g.flag_id)) == 0)
    }

    pub(super) fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let r = &self.world.rooms[self.world.cur_room];
        if tx < 0 || ty < 0 || tx >= r.w as i32 || ty >= r.h as i32 {
            return RoomTile::Solid;
        }
        r.tiles[ty as usize * r.w + tx as usize]
    }

    pub(super) fn update_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
        let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
        self.world.cam_x = (self.world.player.px - WORLD_W * 0.5).clamp(0.0, max_cx);
        self.world.cam_y = (self.world.player.py - WORLD_H * 0.56).clamp(0.0, max_cy);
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
        self.world.player.air_launches_left = 1;
        self.update_camera();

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
        self.world.progress.items.push(item);
        let prev_max = self.world.progress.stats.max_hp;
        self.world.progress.stats = Stats::from_items(&self.world.progress.items);
        if item == ItemId::RimeHeart {
            self.world.player.hp = self.world.progress.stats.max_hp;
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
                    self.restart(0, false);
                    self.world.mode = Mode::DashTutorial;
                    self.world.menu.tutorial_tick = 0;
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
        let slide_now = slide_held || slide_btn;

        let jump_edge = jump_now && !self.world.input.prev_a;
        let slide_edge = slide_now && !self.world.input.prev_b;
        let up_edge = up_now && !self.world.input.prev_up;
        let down_edge = down_now && !self.world.input.prev_down;
        let left_edge = left_now && !self.world.input.prev_left;
        let right_edge = right_now && !self.world.input.prev_right;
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
        if let Some(ref mut dlg) = self.world.dialogue {
            self.world.tick = self.world.tick.wrapping_add(1);
            let cur_speaker = dlg.current_speaker();
            let is_stele_page = cur_speaker == Speaker::Tablet && dlg.page_idx == 0;
            let full_len = dlg.current_text().chars().count();
            if dlg.char_idx < full_len {
                dlg.char_tick += 1;
                if dlg.char_tick >= 2 {
                    dlg.char_tick = 0;
                    if let Some(ch) = dlg.current_text().chars().nth(dlg.char_idx) {
                        if cur_speaker == Speaker::Cube && ch == '?' {
                            self.audio.trigger_voice(true);
                        } else if !is_stele_page && ch.is_alphanumeric() && dlg.char_idx % 2 == 0 {
                            self.audio.trigger_voice(false);
                        }
                    }
                    dlg.char_idx += 1;
                }
            }
            if jump_edge || pause_edge || slide_edge {
                if !dlg.is_page_done() {
                    dlg.char_idx = full_len;
                    self.audio.trigger(Sfx::UiMove);
                } else if dlg.page_idx + 1 < dlg.pages.len() {
                    dlg.page_idx += 1;
                    dlg.char_idx = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                } else {
                    self.world.dialogue = None;
                    self.audio.trigger(Sfx::UiConfirm);
                }
            }
            return self.audio.step_frame_stereo_floor(true, in_boss, biome);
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

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    if jump_edge
                        || slide_edge
                        || cancel_edge
                        || escape_edge
                        || pause_edge
                        || map_edge
                        || up_edge
                        || down_edge
                        || m_confirm
                        || m_cancel
                    {
                        self.world.menu.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return self.audio.step_frame_stereo_floor(true, false, 1);
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.menu.title_cursor >= item_count {
                    self.world.menu.title_cursor = 0;
                }
                if up_edge {
                    self.world.menu.title_cursor =
                        (self.world.menu.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.title_cursor = (self.world.menu.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok && self.world.fx.fade_dir == 0 {
                    let choice = if self.meta.has_save {
                        self.world.menu.title_cursor
                    } else {
                        self.world.menu.title_cursor + 1
                    };
                    match choice {
                        0 => {
                            self.world.menu.pending_continue = true;
                            self.world.fx.fade_dir = 1;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            if self.meta.has_save {
                                self.world.mode = Mode::ConfirmOverwrite;
                                self.world.menu.overwrite_cursor = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            } else {
                                self.world.menu.pending_start_new = true;
                                self.world.fx.fade_dir = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            }
                        }
                        2 => {
                            self.world.menu.show_controls = true;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        _ => {
                            self.should_quit = true;
                            self.audio.trigger(Sfx::UiCancel);
                        }
                    }
                }
                return self.audio.step_frame_stereo_floor(true, false, 1);
            }
            Mode::DashTutorial => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.world.menu.tutorial_tick = self.world.menu.tutorial_tick.saturating_add(1);
                if (jump_edge || slide_edge || pause_edge || m_confirm) && self.world.menu.tutorial_tick > 18 {
                    self.world.mode = Mode::Playing;
                    self.world.progress.biomes_discovered = 1;
                    self.world.fx.biome_card = Some((1, 165));
                    self.world.fx.fade_alpha = 220;
                    self.world.fx.fade_dir = -1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if self.world.menu.tutorial_tick >= 540 {
                    self.world.menu.tutorial_tick = 0; // loop smoothly until player skips/begins
                }
                return self.audio.step_frame_stereo_floor(true, false, 1);
            }
            Mode::ConfirmOverwrite => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if up_edge || down_edge {
                    self.world.menu.overwrite_cursor ^= 1;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_back {
                    self.world.mode = Mode::Title;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_ok {
                    if self.world.menu.overwrite_cursor == 0 {
                        self.world.menu.pending_start_new = true;
                        self.world.fx.fade_dir = 1;
                        self.audio.trigger(Sfx::UiConfirm);
                    } else {
                        self.world.mode = Mode::Title;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                }
                return self.audio.step_frame_stereo_floor(true, false, 1);
            }
            Mode::PauseMenu => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    if menu_back || menu_ok {
                        self.world.menu.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
                const N: u8 = 7;
                if menu_back {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if up_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + N - 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok {
                    self.audio.trigger(Sfx::UiConfirm);
                    match self.world.menu.pause_cursor {
                        0 => self.world.mode = Mode::Playing,
                        1 => self.world.mode = Mode::Paused,
                        2 => self.world.mode = Mode::StatsView,
                        3 => self.world.menu.show_controls = true,
                        4 => self.audio.music_enabled = !self.audio.music_enabled,
                        5 => {
                            let sh = self.world.progress.shrine_room;
                            let (sx, sy) = self.world.rooms[sh].shrine.unwrap_or((74.0, 240.0));
                            self.world.mode = Mode::Playing;
                            self.world.player.hp = self.world.progress.stats.max_hp;
                            self.world.player.soul_hp = self
                                .world
                                .player
                                .soul_hp
                                .max(self.world.progress.stats.base_armor)
                                .min(6);
                            self.world.player.vx = 0.0;
                            self.world.player.vy = 0.0;
                            self.world.player.slide_timer = 0;
                            self.world.player.clinging_wall = 0;
                            self.reset_regular_enemies_on_rest();
                            self.sync_save();
                            self.enter_room(sh, sx, sy, None);
                        }
                        _ => {
                            if self.meta.has_save {
                                self.sync_save();
                            }
                            self.world.mode = Mode::Title;
                            self.world.menu.title_cursor = 0;
                        }
                    }
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::StatsView => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Paused => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if map_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if menu_ok {
                    let sh = self.world.progress.shrine_room;
                    let (sx, sy) = self.world.rooms[sh].shrine.unwrap_or((74.0, 240.0));
                    self.world.mode = Mode::Playing;
                    self.world.player.hp = self.world.progress.stats.max_hp;
                    self.world.player.soul_hp = self.world.progress.stats.base_armor.min(6);
                    self.world.player.hurt_timer = 45;
                    self.world.fx.fade_alpha = 220;
                    self.world.fx.fade_dir = -1;
                    self.reset_regular_enemies_on_rest();
                    self.enter_room(sh, sx, sy, None);
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Won => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if up_edge {
                    self.world.menu.pending_start_new = true;
                    self.world.fx.fade_dir = 1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if menu_ok {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Playing => {
                if pause_edge || escape_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.world.menu.pause_cursor = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
                if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
            }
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
                        "Hostile furnace knight inbound. Definitely an Ashton prank.".into(),
                        "The Cube can see the Ash-Cam rolling behind those pillars.".into(),
                        "Big budget, Ashton. Sliding anyway.".into(),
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
            self.world.player.air_launches_left = 1;
        } else if self.world.player.clinging_wall != 0 {
            self.world.player.air_launches_left = 1;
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

        // --- DOUBLE-TAP LEFT / RIGHT -> ICE-SKATE GLIDE (~1.6x walk speed!) ---
        if right_edge {
            if self.world.player.last_tap_dir == 1 && self.world.player.tap_window > 0 {
                if !self.world.player.skating {
                    self.world.player.skating = true;
                    self.world.player.shade_glint = 7;
                    self.spawn_dust(self.world.player.px, self.world.player.py, -1.0, 4);
                    self.audio.trigger(Sfx::Skate);
                }
                self.world.player.tap_window = 0;
            } else {
                // Turn-skid puff if snapping opposite direction out of a skate!
                if self.world.player.skating && !self.world.player.facing_right && self.world.player.on_ground {
                    self.world.player.skid_timer = 7;
                    self.spawn_dust(self.world.player.px, self.world.player.py, -1.0, 5);
                    self.audio.trigger(Sfx::Land);
                    self.world.player.skating = false;
                }
                self.world.player.last_tap_dir = 1;
                self.world.player.tap_window = DOUBLE_TAP_WINDOW;
            }
        } else if left_edge {
            if self.world.player.last_tap_dir == -1 && self.world.player.tap_window > 0 {
                if !self.world.player.skating {
                    self.world.player.skating = true;
                    self.world.player.shade_glint = 7;
                    self.spawn_dust(self.world.player.px, self.world.player.py, 1.0, 4);
                    self.audio.trigger(Sfx::Skate);
                }
                self.world.player.tap_window = 0;
            } else {
                if self.world.player.skating && self.world.player.facing_right && self.world.player.on_ground {
                    self.world.player.skid_timer = 7;
                    self.spawn_dust(self.world.player.px, self.world.player.py, 1.0, 5);
                    self.audio.trigger(Sfx::Land);
                    self.world.player.skating = false;
                }
                self.world.player.last_tap_dir = -1;
                self.world.player.tap_window = DOUBLE_TAP_WINDOW;
            }
        }
        // Releasing horizontal input ON THE GROUND ends skate cleanly (mid-air preserves skate momentum!)
        if self.world.player.on_ground && !left_now && !right_now && self.world.player.skating {
            self.world.player.skating = false;
            self.world.player.skid_timer = 4;
            self.spawn_dust(
                self.world.player.px,
                self.world.player.py,
                if self.world.player.facing_right { 1.0 } else { -1.0 },
                3,
            );
        }

        // --- SINGLE-FACE TRIANGULAR FROST SPIKES ---
        let was_spikes = self.world.player.spikes_out;
        self.world.player.spikes_out = self.world.progress.spikes_unlocked && spikes_held;
        if !self.world.player.spikes_out {
            self.world.player.clinging_wall = 0;
        } else {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
        if self.world.player.spikes_out && !was_spikes {
            self.world.player.shade_glint = 10;
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xB8F8FF, 8);
            self.audio.trigger(Sfx::SpikesOut);
        } else if !self.world.player.spikes_out && was_spikes {
            self.audio.trigger(Sfx::UiCancel);
        }

        // --- QUICK-TAP ICE TACKLE (< 8f) vs. HOLD BULLET-TIME AIMED LAUNCH (>= 8f) ---
        let can_start_slide = self.world.player.on_ground
            || self.world.player.clinging_wall != 0
            || self.world.player.air_launches_left > 0;

        if slide_edge
            && self.world.player.slide_cd == 0
            && !self.world.player.aiming
            && self.world.player.hold_charge == 0
            && can_start_slide
        {
            self.world.player.hold_charge = 1;
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            self.world.player.aim_dx = ax;
            self.world.player.aim_dy = ay;
        } else if self.world.player.hold_charge > 0 && !self.world.player.aiming {
            if slide_now {
                let (ax, ay) = Self::resolve_aim_dir(
                    self.world.input.analog_x,
                    self.world.input.analog_y,
                    left_now,
                    right_now,
                    up_now,
                    down_now,
                    self.world.player.facing_right,
                );
                self.world.player.aim_dx = ax;
                self.world.player.aim_dy = ay;
                self.world.player.hold_charge += 1;
                if self.world.player.hold_charge >= AIM_HOLD_THRESHOLD {
                    self.world.player.hold_charge = 0;
                    self.world.player.aiming = true;
                    self.world.player.aim_ticks = 0;
                    self.world.player.squash = -0.25;
                    self.world.player.shade_glint = 6;
                    self.audio.trigger(Sfx::UiMove);
                }
            } else {
                self.world.player.hold_charge = 0;
                self.fire_slide(false, left_now, right_now);
            }
        } else if self.world.player.aiming {
            if cancel_edge {
                self.world.player.aiming = false;
                self.world.player.aim_ticks = 0;
                self.audio.trigger(Sfx::UiCancel);
            } else {
                self.world.player.aim_ticks = self.world.player.aim_ticks.saturating_add(1);
                if slide_now {
                    let (ax, ay) = Self::resolve_aim_dir(
                        self.world.input.analog_x,
                        self.world.input.analog_y,
                        left_now,
                        right_now,
                        up_now,
                        down_now,
                        self.world.player.facing_right,
                    );
                    self.world.player.aim_dx = ax;
                    self.world.player.aim_dy = ay;
                    if ax > 0.1 {
                        self.world.player.facing_right = true;
                    } else if ax < -0.1 {
                        self.world.player.facing_right = false;
                    }
                }
                if !slide_now || self.world.player.aim_ticks >= 96 {
                    self.world.player.aiming = false;
                    self.fire_slide(true, left_now, right_now);
                }
            }
        }

        if self.world.player.spikes_out {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }

        let slow_step = !self.world.player.aiming || (self.world.tick % 4) == 0;

        // --- Horizontal Movement (Walk vs. Double-Tap Ice-Skate Glide + Air Momentum!) ---
        let spike_drag = if self.world.player.spikes_out
            && self.world.player.on_ground
            && self.world.player.slide_timer == 0
        {
            0.78
        } else {
            1.0
        };
        let walk_spd = (WALK_SPD + self.world.progress.stats.skate_bonus * 0.45) * spike_drag;
        let skate_spd = (SKATE_SPD + self.world.progress.stats.skate_bonus) * spike_drag;
        let target_spd = if self.world.player.skating {
            skate_spd
        } else {
            walk_spd
        };

        if self.world.player.clinging_wall != 0 && !self.world.player.aiming && self.world.player.slide_timer == 0 {
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.skating = false;
        } else if self.world.player.aiming {
            // Synchronized 0.25x bullet-time drift
        } else if self.world.player.slide_timer > 0 {
            self.world.player.slide_timer -= 1;
            if self.world.tick % 2 == 0 {
                let acol = if self.world.player.is_heavy_launch {
                    0x9DEFFF
                } else {
                    0x4CE3FF
                };
                self.world
                    .fx.afterimages
                    .push((self.world.player.px, self.world.player.py, 8, acol));
            }
            if self.world.player.on_ground {
                let opposing =
                    (self.world.player.vx > 0.5 && left_now) || (self.world.player.vx < -0.5 && right_now);
                if opposing {
                    self.world.player.vx *= 0.78;
                    if self.world.tick % 3 == 0 {
                        self.spawn_dust(self.world.player.px, self.world.player.py, self.world.player.vx.signum(), 1);
                    }
                    if self.world.player.vx.abs() < 2.2 {
                        self.world.player.slide_timer = 0;
                    }
                } else {
                    self.world.player.vx *= 0.985;
                    // Flowing out of a grounded Ice Tackle while holding direction enters Ice-Skate seamlessly!
                    if self.world.player.slide_timer == 0
                        && ((right_now && self.world.player.vx > 1.5)
                            || (left_now && self.world.player.vx < -1.5))
                    {
                        self.world.player.skating = true;
                        self.world.player.run_ticks_dir = 26;
                    }
                }
            }
        } else if right_now && !left_now {
            if !self.world.player.facing_right {
                self.world.player.run_ticks_dir = 0;
            }
            self.world.player.facing_right = true;
            if self.world.player.on_ground && !self.world.player.skating && !self.world.player.spikes_out {
                self.world.player.run_ticks_dir = self.world.player.run_ticks_dir.saturating_add(1);
                if self.world.player.run_ticks_dir >= 26 {
                    self.world.player.skating = true;
                    self.spawn_dust(self.world.player.px - 6.0, self.world.player.py, -1.0, 2);
                    self.audio.trigger(Sfx::Skate);
                }
            }
            if !self.world.player.on_ground && self.world.player.skating && self.world.player.vx > target_spd {
                // Preserve high skate/wavedash air momentum!
            } else {
                // Crisp icy acceleration curve (reaches top speed in ~5 frames, snappy turnaround!)
                let accel = if self.world.player.vx < 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.44
                };
                if self.world.player.vx < target_spd {
                    self.world.player.vx = (self.world.player.vx + accel).min(target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx - accel).max(target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px - 6.0, self.world.player.py, -0.7, 1);
            }
        } else if left_now && !right_now {
            if self.world.player.facing_right {
                self.world.player.run_ticks_dir = 0;
            }
            self.world.player.facing_right = false;
            if self.world.player.on_ground && !self.world.player.skating && !self.world.player.spikes_out {
                self.world.player.run_ticks_dir = self.world.player.run_ticks_dir.saturating_add(1);
                if self.world.player.run_ticks_dir >= 26 {
                    self.world.player.skating = true;
                    self.spawn_dust(self.world.player.px + 6.0, self.world.player.py, 1.0, 2);
                    self.audio.trigger(Sfx::Skate);
                }
            }
            if !self.world.player.on_ground && self.world.player.skating && self.world.player.vx < -target_spd {
                // Preserve high skate/wavedash air momentum!
            } else {
                let accel = if self.world.player.vx > 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.44
                };
                if self.world.player.vx > -target_spd {
                    self.world.player.vx = (self.world.player.vx - accel).max(-target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx + accel).min(-target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px + 6.0, self.world.player.py, 0.7, 1);
            }
        } else if self.world.player.on_ground {
            self.world.player.run_ticks_dir = 0;
            self.world.player.vx *= if self.world.player.skid_timer > 0 { 0.76 } else { 0.65 };
            if self.world.player.vx.abs() < 0.25 {
                self.world.player.vx = 0.0;
            }
        } else {
            // Mid-air skate momentum decays very gently so skate long-jumps soar across chasms!
            self.world.player.vx *= if self.world.player.skating { 0.988 } else { 0.94 };
        }

        // --- Jump / Skate Momentum Long-Jump / Wall-Kick ---
        if self.world.player.jump_buf > 0 && (self.world.player.coyote > 0 || self.world.player.clinging_wall != 0) {
            self.world.progress.seen_flags |= 1 << 13;
            self.world.player.aiming = false;
            self.world.player.hold_charge = 0;
            if self.world.player.clinging_wall == -1 {
                self.world.player.vx = walk_spd + 1.85;
                self.world.player.facing_right = true;
            } else if self.world.player.clinging_wall == 1 {
                self.world.player.vx = -(walk_spd + 1.85);
                self.world.player.facing_right = false;
            }
            self.world.player.clinging_wall = 0;
            self.world.player.vy = JUMP_VEL;
            self.world.player.on_ground = false;
            self.world.player.coyote = 0;
            self.world.player.jump_buf = 0;
            if self.world.player.slide_timer > 0 {
                self.world.player.slide_timer = 0;
                // Ice Wavedash: jumping out of a grounded slide preserves speed as an aerial skate!
                if self.world.player.vx.abs() > 2.8 {
                    self.world.player.skating = true;
                }
                self.world.player.vx = self.world.player.vx.clamp(-5.4, 5.4);
            }
            self.world.player.squash = 0.34;
            self.audio.trigger(Sfx::Jump);
            self.spawn_dust(
                self.world.player.px,
                self.world.player.py,
                if self.world.player.skating {
                    -self.world.player.vx.signum()
                } else {
                    0.0
                },
                if self.world.player.skating { 5 } else { 3 },
            );
        }
        if !jump_now && self.world.player.vy < -2.6 && self.world.player.slide_timer == 0 {
            self.world.player.vy *= 0.80;
        }
        if self.world.player.clinging_wall != 0 {
            self.world.player.vy = 0.0;
        } else if !self.world.player.aiming
            && (self.world.player.slide_timer == 0
                || self.world.player.vy.abs() > 0.25
                || !self.world.player.on_ground)
        {
            // Apex hang-time for crisp mid-air control + slightly punchier fall!
            let grav_mult = if self.world.player.slide_timer > 0 {
                0.58
            } else if self.world.player.vy.abs() < 1.1 && jump_now {
                0.55
            } else if self.world.player.vy > 1.2 {
                1.14
            } else {
                1.0
            };
            self.world.player.vy = (self.world.player.vy + GRAVITY * grav_mult).min(MAX_FALL);
        } else if self.world.player.aiming && slow_step && !self.world.player.on_ground {
            self.world.player.vy = (self.world.player.vy + GRAVITY).min(MAX_FALL);
        }

        // --- Move + Collisions ---
        if slow_step && self.world.player.clinging_wall == 0 {
            let was_ground = self.world.player.on_ground;
            let fall_v = self.world.player.vy;
            let prev_y = self.world.player.py;
            self.world.player.px += self.world.player.vx;
            self.world.player.py += self.world.player.vy;
            self.world.player.on_ground = false;
            // Reflect off 45-degree Ice Prisms BEFORE wall/ceiling collision so flush ceilings never swallow `vy`!
            if !self.check_prism_reflect() {
                self.resolve_x();
                let block_down_drop = self.is_door_gated_closed(self.world.cur_room, DoorSide::Down);
                self.resolve_y(prev_y, down_now && !block_down_drop);
            }
            if !was_ground && self.world.player.on_ground && fall_v > 2.2 {
                self.world.player.squash = -0.32;
                self.spawn_dust(self.world.player.px, self.world.player.py, 0.0, 4);
                self.audio.trigger(Sfx::Land);
            }
        }

        self.update_closed_gates();
        self.update_bumpers();
        self.update_rime_barriers();
        self.update_urns_and_levers();
        self.update_camera();

        if !self.room_boss_locked() && self.world.fx.room_grace == 0 {
            self.check_doors(down_now);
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

        // --- Room clear / Boss 1 (`The Kiln Warden`) unlocks directional triangular `Frost Spikes`! ---
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            self.world.rooms[cur].cleared = true;
            if let Some(bid) = self.world.rooms[cur].boss_id {
                self.world.progress.bosses_defeated |= 1u8 << bid;
                if bid == 0 && !self.world.progress.spikes_unlocked {
                    self.world.progress.spikes_unlocked = true;
                    self.world.progress.gates_open |= 1u8 << 2; // Unlock the Cooling Flue ceiling exit!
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
                            "Hold C to stick to sheer walls and smash frozen iron, uh, yeah?".into(),
                        ],
                    );
                }
                self.sync_save();
            } else {
                self.audio.trigger(Sfx::ItemGet);
            }
        }

        self.audio.step_frame_stereo_floor(true, in_boss, biome)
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
}

pub(super) trait BannerExt {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16);
}
impl BannerExt for Option<(String, String, u32, u16)> {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16) {
        *self = Some((t1, t2, col, frames));
    }
}
