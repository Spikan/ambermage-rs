//! THE CUBE — Act I: The Ashen Belfry simulation core.
//! Pure-collision physics & movement with ZERO legacy wizard code:
//! - Double-Tap `Left / Right`: crisp **Ice-Skate Glide** (`~1.6x` walk speed) carrying momentum
//!   into soaring long-jumps, with frost shavings and turn-skid puffs!
//! - Quick-Tap `SLIDE` (`< 8f`): instant zero-slowdown **Ice Tackle** (`1 dmg`)
//! - Hold `SLIDE` (`>= 8f`): `0.25x` Bullet-Time **360° Aimed Launch** (`2 dmg`, bank shots, 1
//!   mid-air launch refreshed by ground, wall-cling, Tarnished Bells, and Censer Wisps!)
//! - Hold `SPIKES` (`C / Q / Right-Click / L1`): single-face triangular **Frost Spikes** (`SpikeFace`)
//!   that cling to sheer walls/ceilings, shatter Iron-Rime Barriers, and pierce shields (`+2 dmg`).

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{RENDER_SCALE, SCREEN_H, SCREEN_W, WORLD_H, WORLD_W};
use crate::gfx::bake_vignette_lut;
use crate::items::{ItemId, Stats};
use crate::rooms::{EnemyKind, PedestalKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{
    DamagePop, Dialogue, Enemy, InputDevice, Mode, Particle, Pickup, PickupKind, Projectile,
    Speaker, SpikeFace, Transition, WorldState,
};
use crate::world::{build_world, DoorSide};

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 7.4;
const JUMP_VEL: f32 = -6.9;
const WALK_SPD: f32 = 2.65;
const SKATE_SPD: f32 = 4.25; // ~1.6x walk speed on double-tap Left/Right!
const DOUBLE_TAP_WINDOW: u8 = 16;
const TACKLE_SPD: f32 = 5.4;
const TACKLE_FRAMES: u8 = 14;
const SLIDE_SPD: f32 = 6.4;
const SLIDE_FRAMES: u8 = 26;
const AIM_HOLD_THRESHOLD: u8 = 8;
const HALF_W: f32 = 10.0;
const CUBE_H: f32 = 24.0;

pub struct CubeGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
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
        (self.world.px - self.world.cam_x) * RENDER_SCALE
    }

    /// Player center Y in high-res `960×540` canvas pixels.
    pub fn player_screen_y(&self) -> f32 {
        (self.world.py - 12.0 - self.world.cam_y) * RENDER_SCALE
    }

    pub fn set_analog_aim(&mut self, ax: f32, ay: f32) {
        let mag = (ax * ax + ay * ay).sqrt();
        if mag > 0.22 {
            self.world.analog_x = ax / mag;
            self.world.analog_y = ay / mag;
        } else {
            self.world.analog_x = 0.0;
            self.world.analog_y = 0.0;
        }
    }

    pub fn set_input_device(&mut self, device: InputDevice) {
        self.world.input_device = device;
        if device != InputDevice::KeyboardMouse {
            self.world.mouse_visible = false;
        }
    }

    /// Update mouse cursor position in `480×270` logical canvas coordinates.
    pub fn set_mouse_pos(&mut self, sx: f32, sy: f32, visible: bool) {
        self.world.mouse_x = sx.clamp(0.0, (SCREEN_W - 1) as f32);
        self.world.mouse_y = sy.clamp(0.0, (SCREEN_H - 1) as f32);
        self.world.mouse_visible = visible;
    }

    /// Queue a menu scroll wheel tick (`dy < 0` moves up, `dy > 0` moves down).
    pub fn mouse_scroll(&mut self, dy: i8) {
        if dy != 0 {
            self.world.input_device = InputDevice::KeyboardMouse;
            self.world.pending_wheel = if dy < 0 { -1 } else { 1 };
        }
    }

    /// Hover menu items at `480×270` logical canvas coordinates.
    pub fn mouse_menu_move(&mut self, sx: f32, sy: f32) {
        match self.world.mode {
            Mode::Title if !self.world.show_controls => {
                if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                    for i in 0..item_count {
                        let y = 142.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.title_cursor != i {
                                self.world.title_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.overwrite_cursor != i {
                                self.world.overwrite_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu => {
                if (134.0..=346.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 98.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.pause_cursor != i {
                                self.world.pause_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Click menu items at `480×270` logical coordinates (`right_click` acts as Back/Cancel).
    pub fn mouse_menu_click(&mut self, sx: f32, sy: f32, right_click: bool) {
        self.world.input_device = InputDevice::KeyboardMouse;
        if right_click {
            self.world.pending_menu_cancel = true;
            return;
        }
        match self.world.mode {
            Mode::Title => {
                if self.world.show_controls {
                    self.world.pending_menu_cancel = true;
                } else if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                    for i in 0..item_count {
                        let y = 142.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.title_cursor = i;
                            self.world.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.overwrite_cursor = i;
                            self.world.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu => {
                if (134.0..=346.0).contains(&sx) {
                    for i in 0..6u8 {
                        let y = 98.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.pause_cursor = i;
                            self.world.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::StatsView | Mode::Paused | Mode::Dead | Mode::Won | Mode::DashTutorial => {
                self.world.pending_menu_confirm = true;
            }
            Mode::Playing => {}
        }
    }

    pub fn load_meta(&mut self, encoded: &str) {
        self.meta = MetaSave::decode(encoded);
    }

    pub fn export_meta(&self) -> String {
        self.meta.encode()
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
            self.world.fade_alpha = 256;
            self.world.fade_dir = -1;
            self.world.biomes_discovered = 1;
            self.world.biome_card = Some((1, 165));
            self.world.room_toast = 0;
        }
    }

    pub fn continue_from_save(&mut self) {
        if !self.meta.has_save {
            self.restart(0, true);
            return;
        }
        let mut w = Self::init_world(Mode::Playing);
        w.shrine_room = (self.meta.shrine_room as usize).min(w.rooms.len().saturating_sub(1));
        w.shop_bought = self.meta.shop_bought;
        w.gates_open = self.meta.gates_open;
        w.broken_crystals_mask = self.meta.broken_crystals_mask;
        w.spikes_unlocked = self.meta.spikes_unlocked;
        w.bosses_defeated = self.meta.bosses_defeated;
        w.gold = self.meta.gold;
        w.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.biomes_discovered = self.meta.biomes_discovered;
        w.seen_flags = self.meta.seen_flags;
        w.items = self.meta.items_vec();
        w.stats = Stats::from_items(&w.items);
        w.hp = w.stats.max_hp;
        w.soul_hp = w.stats.base_armor.min(6);
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
            for b in &mut r.barriers {
                if (w.broken_crystals_mask & (1u32 << b.id)) != 0 {
                    b.broken = true;
                }
            }
            for p in &mut r.pedestals {
                if let Some(sb) = p.shop_bit {
                    if (w.shop_bought & (1u8 << sb)) != 0 {
                        p.taken = true;
                    }
                } else if p.price == 0 && (self.meta.taken_rooms_mask & (1u32 << i)) != 0 {
                    p.taken = true;
                }
            }
            if let Some(bid) = r.boss_id {
                if (w.bosses_defeated & (1u8 << bid)) != 0 {
                    r.cleared = true;
                }
            }
        }
        let spawn_room = w.shrine_room;
        let (sx, sy) = w.rooms[spawn_room].shrine.unwrap_or((74.0, 240.0));
        self.world = w;
        self.world.fade_alpha = 256;
        self.world.fade_dir = -1;
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(spawn_room, sx, sy, None);
    }

    pub(crate) fn sync_save(&mut self) {
        self.meta.has_save = true;
        self.meta.shrine_room = self.world.shrine_room as u32;
        self.meta.shop_bought = self.world.shop_bought;
        self.meta.gates_open = self.world.gates_open;
        self.meta.broken_crystals_mask = self.world.broken_crystals_mask;
        self.meta.spikes_unlocked = self.world.spikes_unlocked;
        self.meta.bosses_defeated = self.world.bosses_defeated;
        self.meta.gold = self.world.gold;
        self.meta.deaths = self.world.deaths;
        self.meta.run_ticks = self.world.run_ticks;
        self.meta.biomes_discovered = self.world.biomes_discovered;
        self.meta.seen_flags = self.world.seen_flags;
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
        for &it in &self.world.items {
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
            shrine_room: 0,
            shop_bought: 0,
            gates_open: 0,
            broken_crystals_mask: 0,
            spikes_unlocked: false,
            spikes_out: false,
            spike_face: SpikeFace::Right,
            clinging_wall: 0,
            bosses_defeated: 0,
            seen_flags: 0,
            px: 74.0,
            py: 240.0,
            cam_x: 0.0,
            cam_y: 0.0,
            vx: 0.0,
            vy: 0.0,
            facing_right: true,
            on_ground: true,
            coyote: 0,
            jump_buf: 0,
            hurt_timer: 0,
            hp: stats.max_hp,
            soul_hp: 0,
            gold: 0,
            deaths: 0,
            items: Vec::new(),
            stats,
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
            analog_x: 0.0,
            analog_y: 0.0,
            aim_ticks: 0,
            air_launches_left: 1,
            squash: 0.0,
            shade_glint: 0,
            enemy_hit_cd: 0,
            wall_hit_cd: 0,
            fade_alpha: 0,
            fade_dir: 0,
            pending_start_new: false,
            pending_continue: false,
            boss_drop_timer: 0,
            dialogue: None,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            dmg_pops: Vec::new(),
            afterimages: Vec::new(),
            shockwaves: Vec::new(),
            banner: None,
            biome_card: None,
            biomes_discovered: 0,
            room_toast: 0,
            hitstop: 0,
            shake: 0,
            prev_a: false,
            prev_b: false,
            prev_c: false,
            prev_up: false,
            prev_down: false,
            prev_left: false,
            prev_right: false,
            prev_start: false,
            prev_map: false,
            title_cursor: 0,
            show_controls: false,
            pause_cursor: 0,
            overwrite_cursor: 0,
            tutorial_tick: 0,
            input_device: InputDevice::default(),
            pending_wheel: 0,
            pending_menu_confirm: false,
            pending_menu_cancel: false,
            mouse_x: 240.0,
            mouse_y: 135.0,
            mouse_visible: false,
            ashton_seen: 0,
            room_grace: 0,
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
            .any(|g| g.side == side && (self.world.gates_open & (1u8 << g.flag_id)) == 0)
    }

    fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let r = &self.world.rooms[self.world.cur_room];
        if tx < 0 || ty < 0 || tx >= r.w as i32 || ty >= r.h as i32 {
            return RoomTile::Solid;
        }
        r.tiles[ty as usize * r.w + tx as usize]
    }

    fn update_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = (r.w as f32 * TILE as f32 - WORLD_W).max(0.0);
        let max_cy = (r.h as f32 * TILE as f32 - WORLD_H).max(0.0);
        self.world.cam_x = (self.world.px - WORLD_W * 0.5).clamp(0.0, max_cx);
        self.world.cam_y = (self.world.py - WORLD_H * 0.56).clamp(0.0, max_cy);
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
        self.world.px = sx;
        self.world.py = sy;
        self.world.room_grace = 14;
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.afterimages.clear();
        self.world.shockwaves.clear();
        self.world.enemies.clear();
        self.world.clinging_wall = 0;
        self.world.hold_charge = 0;
        self.world.aiming = false;
        self.world.air_launches_left = 1;
        self.update_camera();

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        let b_bit = 1u8 << ((room.biome.saturating_sub(1)) % 5);
        if self.world.mode == Mode::Playing && (self.world.biomes_discovered & b_bit) == 0 {
            self.world.biomes_discovered |= b_bit;
            self.world.biome_card = Some((room.biome, 165));
            self.world.room_toast = 0;
        } else {
            self.world.room_toast = if room.id == 0 { 0 } else { 90 };
        }

        let boss_done = room
            .boss_id
            .map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0)
            .unwrap_or(false);
        let is_boss_live = room.kind == RoomKind::Boss && !boss_done;
        if is_boss_live {
            room.cleared = false;
            self.world.boss_drop_timer = 52;
        } else {
            self.world.boss_drop_timer = 0;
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
        self.world.items.push(item);
        let prev_max = self.world.stats.max_hp;
        self.world.stats = Stats::from_items(&self.world.items);
        if item == ItemId::RimeHeart {
            self.world.hp = self.world.stats.max_hp;
        } else if item == ItemId::IroncladRime {
            self.world.soul_hp = (self.world.soul_hp + 2).min(6);
        } else if self.world.stats.max_hp > prev_max {
            self.world.hp =
                (self.world.hp + (self.world.stats.max_hp - prev_max)).min(self.world.stats.max_hp);
        }
        if item == ItemId::SpireKeystone {
            self.meta.wins = self.meta.wins.saturating_add(1);
            self.world.mode = Mode::Won;
            self.audio.trigger(Sfx::BossWin);
        } else {
            self.audio.trigger(Sfx::ItemGet);
            self.world
                .banner
                .push_or_replace(item.name().into(), item.desc().into(), item.color(), 165);
        }
        self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 22);
        self.sync_save();
    }

    fn reset_regular_enemies_on_rest(&mut self) {
        for r in &mut self.world.rooms {
            if !matches!(
                r.kind,
                RoomKind::Boss | RoomKind::Start | RoomKind::Shop | RoomKind::Treasure
            ) {
                r.cleared = false;
            }
        }
    }

    fn start_dialogue(&mut self, speaker: Speaker, pages: Vec<String>) {
        self.world.dialogue = Some(Dialogue {
            speaker,
            page_speakers: Vec::new(),
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
        });
    }

    fn start_scripted_dialogue(&mut self, lines: Vec<(Speaker, &str)>) {
        let first_speaker = lines.first().map(|l| l.0).unwrap_or(Speaker::Cube);
        let page_speakers = lines.iter().map(|l| l.0).collect();
        let pages = lines.into_iter().map(|l| l.1.to_string()).collect();
        self.world.dialogue = Some(Dialogue {
            speaker: first_speaker,
            page_speakers,
            pages,
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
        });
    }

    fn compute_spike_face(&self, left: bool, right: bool, up: bool, down: bool) -> SpikeFace {
        if self.world.clinging_wall == -1 {
            return SpikeFace::Left;
        }
        if self.world.clinging_wall == 1 {
            return SpikeFace::Right;
        }
        if self.world.clinging_wall == 2 {
            return SpikeFace::Up;
        }
        let amag = (self.world.analog_x * self.world.analog_x
            + self.world.analog_y * self.world.analog_y)
            .sqrt();
        let (dx, dy) = if self.world.aiming || self.world.hold_charge > 0 {
            (self.world.aim_dx, self.world.aim_dy)
        } else if left || right || up || down || amag > 0.28 {
            Self::resolve_aim_dir(
                self.world.analog_x,
                self.world.analog_y,
                left,
                right,
                up,
                down,
                self.world.facing_right,
            )
        } else if self.world.slide_timer > 0
            && (self.world.vx.abs() > 0.6 || self.world.vy.abs() > 0.6)
        {
            (self.world.vx, self.world.vy)
        } else {
            (if self.world.facing_right { 1.0 } else { -1.0 }, 0.0)
        };
        if dy.abs() > dx.abs() * 1.05 {
            if dy < 0.0 {
                SpikeFace::Up
            } else {
                SpikeFace::Down
            }
        } else if dx >= 0.0 {
            SpikeFace::Right
        } else {
            SpikeFace::Left
        }
    }

    pub fn step_frame(
        &mut self,
        input: InputState,
        slide_held: bool,
        spikes_held: bool,
    ) -> Vec<i16> {
        let biome = self.world.rooms[self.world.cur_room].biome;

        if self.world.fade_dir != 0 {
            self.world.fade_alpha =
                (self.world.fade_alpha + self.world.fade_dir as i32 * 16).clamp(0, 256);
            if self.world.fade_dir > 0 && self.world.fade_alpha >= 256 {
                if self.world.pending_start_new {
                    self.world.pending_start_new = false;
                    self.meta = MetaSave::default();
                    self.meta_dirty = true;
                    self.restart(0, false);
                    self.world.mode = Mode::DashTutorial;
                    self.world.tutorial_tick = 0;
                    self.world.fade_alpha = 256;
                    self.world.fade_dir = -1;
                    self.sync_save();
                } else if self.world.pending_continue {
                    self.world.pending_continue = false;
                    self.continue_from_save();
                } else {
                    self.world.fade_dir = -1;
                }
            } else if self.world.fade_dir < 0 && self.world.fade_alpha <= 0 {
                self.world.fade_dir = 0;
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
        let slide_now = slide_held || slide_btn;

        let jump_edge = jump_now && !self.world.prev_a;
        let slide_edge = slide_now && !self.world.prev_b;
        let up_edge = up_now && !self.world.prev_up;
        let down_edge = down_now && !self.world.prev_down;
        let left_edge = left_now && !self.world.prev_left;
        let right_edge = right_now && !self.world.prev_right;
        let pause_edge = pause_now && !self.world.prev_start;
        let map_edge = map_now && !self.world.prev_map;

        self.world.prev_a = jump_now;
        self.world.prev_b = slide_now;
        self.world.prev_c = spikes_held;
        self.world.prev_up = up_now;
        self.world.prev_down = down_now;
        self.world.prev_left = left_now;
        self.world.prev_right = right_now;
        self.world.prev_start = pause_now;
        self.world.prev_map = map_now;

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
        let wheel = self.world.pending_wheel;
        self.world.pending_wheel = 0;
        let m_confirm = self.world.pending_menu_confirm;
        self.world.pending_menu_confirm = false;
        let m_cancel = self.world.pending_menu_cancel;
        self.world.pending_menu_cancel = false;
        let up_edge = up_edge || wheel < 0;
        let down_edge = down_edge || wheel > 0;
        let menu_ok = jump_edge || pause_edge || m_confirm;
        let menu_back = slide_edge || m_cancel;

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.show_controls {
                    if jump_edge
                        || slide_edge
                        || pause_edge
                        || map_edge
                        || up_edge
                        || down_edge
                        || m_confirm
                        || m_cancel
                    {
                        self.world.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return self.audio.step_frame_stereo_floor(true, false, 1);
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.title_cursor >= item_count {
                    self.world.title_cursor = 0;
                }
                if up_edge {
                    self.world.title_cursor =
                        (self.world.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.title_cursor = (self.world.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok && self.world.fade_dir == 0 {
                    let choice = if self.meta.has_save {
                        self.world.title_cursor
                    } else {
                        self.world.title_cursor + 1
                    };
                    match choice {
                        0 => {
                            self.world.pending_continue = true;
                            self.world.fade_dir = 1;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            if self.meta.has_save {
                                self.world.mode = Mode::ConfirmOverwrite;
                                self.world.overwrite_cursor = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            } else {
                                self.world.pending_start_new = true;
                                self.world.fade_dir = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            }
                        }
                        2 => {
                            self.world.show_controls = true;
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
                self.world.tutorial_tick = self.world.tutorial_tick.saturating_add(1);
                if (jump_edge || slide_edge || pause_edge || m_confirm) && self.world.tutorial_tick > 18 {
                    self.world.mode = Mode::Playing;
                    self.world.biomes_discovered = 1;
                    self.world.biome_card = Some((1, 165));
                    self.world.fade_alpha = 220;
                    self.world.fade_dir = -1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if self.world.tutorial_tick >= 540 {
                    self.world.tutorial_tick = 0; // loop smoothly until player skips/begins
                }
                return self.audio.step_frame_stereo_floor(true, false, 1);
            }
            Mode::ConfirmOverwrite => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if up_edge || down_edge {
                    self.world.overwrite_cursor ^= 1;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_back {
                    self.world.mode = Mode::Title;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_ok {
                    if self.world.overwrite_cursor == 0 {
                        self.world.pending_start_new = true;
                        self.world.fade_dir = 1;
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
                const N: u8 = 6;
                if menu_back {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if up_edge {
                    self.world.pause_cursor = (self.world.pause_cursor + N - 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.pause_cursor = (self.world.pause_cursor + 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok {
                    self.audio.trigger(Sfx::UiConfirm);
                    match self.world.pause_cursor {
                        0 => self.world.mode = Mode::Playing,
                        1 => self.world.mode = Mode::Paused,
                        2 => self.world.mode = Mode::StatsView,
                        3 => self.audio.music_enabled = !self.audio.music_enabled,
                        4 => {
                            let sh = self.world.shrine_room;
                            let (sx, sy) = self.world.rooms[sh].shrine.unwrap_or((74.0, 240.0));
                            self.world.mode = Mode::Playing;
                            self.world.hp = self.world.stats.max_hp;
                            self.reset_regular_enemies_on_rest();
                            self.enter_room(sh, sx, sy, None);
                        }
                        _ => {
                            self.world.mode = Mode::Title;
                            self.world.title_cursor = 0;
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
                    let sh = self.world.shrine_room;
                    let (sx, sy) = self.world.rooms[sh].shrine.unwrap_or((74.0, 240.0));
                    self.world.mode = Mode::Playing;
                    self.world.hp = self.world.stats.max_hp;
                    self.world.soul_hp = self.world.stats.base_armor.min(6);
                    self.world.hurt_timer = 45;
                    self.world.fade_alpha = 220;
                    self.world.fade_dir = -1;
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
                    self.world.pending_start_new = true;
                    self.world.fade_dir = 1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if menu_ok {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Playing => {
                if pause_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.world.pause_cursor = 0;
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
        self.world.room_grace = self.world.room_grace.saturating_sub(1);
        self.world.room_toast = self.world.room_toast.saturating_sub(1);
        self.world.shade_glint = self.world.shade_glint.saturating_sub(1);
        self.world.enemy_hit_cd = self.world.enemy_hit_cd.saturating_sub(1);
        self.world.wall_hit_cd = self.world.wall_hit_cd.saturating_sub(1);
        self.world.tap_window = self.world.tap_window.saturating_sub(1);
        self.world.skid_timer = self.world.skid_timer.saturating_sub(1);
        self.world.squash *= 0.80;
        if self.world.shake > 0 {
            self.world.shake -= 1;
        }
        if let Some((_, _, _, ref mut f)) = self.world.banner {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.banner = None;
            }
        }
        if let Some((_, ref mut f)) = self.world.biome_card {
            if *f > 1 {
                *f -= 1;
            } else {
                self.world.biome_card = None;
            }
        }
        if self.world.hitstop > 0 {
            self.world.hitstop -= 1;
            self.update_particles();
            return self.audio.step_frame_stereo_floor(true, in_boss, biome);
        }

        // Boss 1 (`The Kiln Warden`) drop-in + third-person Cube intro
        if self.world.boss_drop_timer > 0 {
            self.world.boss_drop_timer -= 1;
            let mut slammed = None;
            if let Some(boss) = self.world.enemies.first_mut() {
                if boss.y < 240.0 {
                    boss.y = (boss.y + 9.0).min(240.0);
                    if boss.y >= 240.0 {
                        slammed = Some(boss.x);
                    }
                }
            }
            if let Some(bx) = slammed {
                self.world.shake = 10;
                self.world.shockwaves.push((bx, 236.0, 18, 0xFF8838));
                self.spawn_burst(bx, 238.0, 0xFFB07A, 20);
                self.audio.trigger(Sfx::Shatter);
            }
            if self.world.boss_drop_timer == 0 && (self.world.seen_flags & (1 << 11)) == 0 {
                self.world.seen_flags |= 1 << 11;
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

        if self.world.hurt_timer > 0 {
            self.world.hurt_timer -= 1;
        }
        if self.world.slide_cd > 0 {
            self.world.slide_cd -= 1;
        }
        if self.world.on_ground {
            self.world.coyote = 6;
            self.world.air_launches_left = 1;
        } else if self.world.clinging_wall != 0 {
            self.world.air_launches_left = 1;
        } else if self.world.coyote > 0 {
            self.world.coyote -= 1;
        }
        if jump_edge {
            self.world.jump_buf = 6;
        } else if self.world.jump_buf > 0 {
            self.world.jump_buf -= 1;
        }

        if left_now || right_now {
            self.world.seen_flags |= 1 << 12;
        }

        // --- DOUBLE-TAP LEFT / RIGHT -> ICE-SKATE GLIDE (~1.6x walk speed!) ---
        if right_edge {
            if self.world.last_tap_dir == 1 && self.world.tap_window > 0 {
                if !self.world.skating {
                    self.world.skating = true;
                    self.world.shade_glint = 7;
                    self.spawn_dust(self.world.px, self.world.py, -1.0, 4);
                    self.audio.trigger(Sfx::Skate);
                }
                self.world.tap_window = 0;
            } else {
                // Turn-skid puff if snapping opposite direction out of a skate!
                if self.world.skating && !self.world.facing_right && self.world.on_ground {
                    self.world.skid_timer = 7;
                    self.spawn_dust(self.world.px, self.world.py, -1.0, 5);
                    self.audio.trigger(Sfx::Land);
                    self.world.skating = false;
                }
                self.world.last_tap_dir = 1;
                self.world.tap_window = DOUBLE_TAP_WINDOW;
            }
        } else if left_edge {
            if self.world.last_tap_dir == -1 && self.world.tap_window > 0 {
                if !self.world.skating {
                    self.world.skating = true;
                    self.world.shade_glint = 7;
                    self.spawn_dust(self.world.px, self.world.py, 1.0, 4);
                    self.audio.trigger(Sfx::Skate);
                }
                self.world.tap_window = 0;
            } else {
                if self.world.skating && self.world.facing_right && self.world.on_ground {
                    self.world.skid_timer = 7;
                    self.spawn_dust(self.world.px, self.world.py, 1.0, 5);
                    self.audio.trigger(Sfx::Land);
                    self.world.skating = false;
                }
                self.world.last_tap_dir = -1;
                self.world.tap_window = DOUBLE_TAP_WINDOW;
            }
        }
        // Releasing horizontal input ON THE GROUND ends skate cleanly (mid-air preserves skate momentum!)
        if self.world.on_ground && !left_now && !right_now && self.world.skating {
            self.world.skating = false;
            self.world.skid_timer = 4;
            self.spawn_dust(
                self.world.px,
                self.world.py,
                if self.world.facing_right { 1.0 } else { -1.0 },
                3,
            );
        }

        // --- SINGLE-FACE TRIANGULAR FROST SPIKES ---
        let was_spikes = self.world.spikes_out;
        self.world.spikes_out = self.world.spikes_unlocked && spikes_held;
        if !self.world.spikes_out {
            self.world.clinging_wall = 0;
        } else {
            self.world.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
        if self.world.spikes_out && !was_spikes {
            self.world.shade_glint = 10;
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xB8F8FF, 8);
            self.audio.trigger(Sfx::SpikesOut);
        } else if !self.world.spikes_out && was_spikes {
            self.audio.trigger(Sfx::UiCancel);
        }

        // --- QUICK-TAP ICE TACKLE (< 8f) vs. HOLD BULLET-TIME AIMED LAUNCH (>= 8f) ---
        let can_start_slide = self.world.on_ground
            || self.world.clinging_wall != 0
            || self.world.air_launches_left > 0;

        if slide_edge
            && self.world.slide_cd == 0
            && !self.world.aiming
            && self.world.hold_charge == 0
            && can_start_slide
        {
            self.world.hold_charge = 1;
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.analog_x,
                self.world.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.facing_right,
            );
            self.world.aim_dx = ax;
            self.world.aim_dy = ay;
        } else if self.world.hold_charge > 0 && !self.world.aiming {
            if slide_now {
                let (ax, ay) = Self::resolve_aim_dir(
                    self.world.analog_x,
                    self.world.analog_y,
                    left_now,
                    right_now,
                    up_now,
                    down_now,
                    self.world.facing_right,
                );
                self.world.aim_dx = ax;
                self.world.aim_dy = ay;
                self.world.hold_charge += 1;
                if self.world.hold_charge >= AIM_HOLD_THRESHOLD {
                    self.world.hold_charge = 0;
                    self.world.aiming = true;
                    self.world.aim_ticks = 0;
                    self.world.squash = -0.25;
                    self.world.shade_glint = 6;
                    self.audio.trigger(Sfx::UiMove);
                }
            } else {
                self.world.hold_charge = 0;
                self.fire_slide(false, left_now, right_now);
            }
        } else if self.world.aiming {
            self.world.aim_ticks = self.world.aim_ticks.saturating_add(1);
            if slide_now {
                let (ax, ay) = Self::resolve_aim_dir(
                    self.world.analog_x,
                    self.world.analog_y,
                    left_now,
                    right_now,
                    up_now,
                    down_now,
                    self.world.facing_right,
                );
                self.world.aim_dx = ax;
                self.world.aim_dy = ay;
                if ax > 0.1 {
                    self.world.facing_right = true;
                } else if ax < -0.1 {
                    self.world.facing_right = false;
                }
            }
            if !slide_now || self.world.aim_ticks >= 96 {
                self.world.aiming = false;
                self.fire_slide(true, left_now, right_now);
            }
        }

        if self.world.spikes_out {
            self.world.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }

        let slow_step = !self.world.aiming || (self.world.tick % 4) == 0;

        // --- Horizontal Movement (Walk vs. Double-Tap Ice-Skate Glide + Air Momentum!) ---
        let walk_spd = WALK_SPD + self.world.stats.skate_bonus * 0.45;
        let skate_spd = SKATE_SPD + self.world.stats.skate_bonus;
        let target_spd = if self.world.skating {
            skate_spd
        } else {
            walk_spd
        };

        if self.world.clinging_wall != 0 && !self.world.aiming && self.world.slide_timer == 0 {
            self.world.vx = 0.0;
            self.world.vy = 0.0;
            self.world.skating = false;
        } else if self.world.aiming {
            // Synchronized 0.25x bullet-time drift
        } else if self.world.slide_timer > 0 {
            self.world.slide_timer -= 1;
            if self.world.tick % 2 == 0 {
                let acol = if self.world.is_heavy_launch {
                    0x9DEFFF
                } else {
                    0x4CE3FF
                };
                self.world
                    .afterimages
                    .push((self.world.px, self.world.py, 8, acol));
            }
            if self.world.on_ground {
                let opposing =
                    (self.world.vx > 0.5 && left_now) || (self.world.vx < -0.5 && right_now);
                if opposing {
                    self.world.vx *= 0.78;
                    if self.world.tick % 3 == 0 {
                        self.spawn_dust(self.world.px, self.world.py, self.world.vx.signum(), 1);
                    }
                    if self.world.vx.abs() < 2.2 {
                        self.world.slide_timer = 0;
                    }
                } else {
                    self.world.vx *= 0.985;
                }
            }
        } else if right_now && !left_now {
            self.world.facing_right = true;
            if !self.world.on_ground && self.world.skating && self.world.vx > target_spd {
                // Preserve high skate/launch air momentum!
            } else {
                self.world.vx = target_spd;
            }
            if self.world.skating && self.world.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.px - 6.0, self.world.py, -0.7, 1);
            }
        } else if left_now && !right_now {
            self.world.facing_right = false;
            if !self.world.on_ground && self.world.skating && self.world.vx < -target_spd {
                // Preserve high skate/launch air momentum!
            } else {
                self.world.vx = -target_spd;
            }
            if self.world.skating && self.world.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.px + 6.0, self.world.py, 0.7, 1);
            }
        } else if self.world.on_ground {
            self.world.vx *= if self.world.skid_timer > 0 { 0.76 } else { 0.65 };
            if self.world.vx.abs() < 0.25 {
                self.world.vx = 0.0;
            }
        } else {
            // Mid-air skate momentum decays very gently so skate long-jumps soar across chasms!
            self.world.vx *= if self.world.skating { 0.988 } else { 0.94 };
        }

        // --- Jump / Skate Momentum Long-Jump / Wall-Kick ---
        if self.world.jump_buf > 0 && (self.world.coyote > 0 || self.world.clinging_wall != 0) {
            self.world.seen_flags |= 1 << 13;
            self.world.aiming = false;
            self.world.hold_charge = 0;
            if self.world.clinging_wall == -1 {
                self.world.vx = walk_spd + 1.85;
                self.world.facing_right = true;
            } else if self.world.clinging_wall == 1 {
                self.world.vx = -(walk_spd + 1.85);
                self.world.facing_right = false;
            }
            self.world.clinging_wall = 0;
            self.world.vy = JUMP_VEL;
            self.world.on_ground = false;
            self.world.coyote = 0;
            self.world.jump_buf = 0;
            if self.world.slide_timer > 0 {
                self.world.slide_timer = 0;
                self.world.vx = self.world.vx.clamp(-5.2, 5.2);
            }
            self.world.squash = 0.34;
            self.audio.trigger(Sfx::Jump);
            self.spawn_dust(
                self.world.px,
                self.world.py,
                if self.world.skating {
                    -self.world.vx.signum()
                } else {
                    0.0
                },
                if self.world.skating { 5 } else { 3 },
            );
        }
        if !jump_now && self.world.vy < -2.6 && self.world.slide_timer == 0 {
            self.world.vy *= 0.80;
        }
        if self.world.clinging_wall != 0 {
            self.world.vy = 0.0;
        } else if !self.world.aiming
            && (self.world.slide_timer == 0
                || self.world.vy.abs() > 0.25
                || !self.world.on_ground)
        {
            self.world.vy = (self.world.vy
                + GRAVITY * if self.world.slide_timer > 0 { 0.58 } else { 1.0 })
            .min(MAX_FALL);
        } else if self.world.aiming && slow_step && !self.world.on_ground {
            self.world.vy = (self.world.vy + GRAVITY).min(MAX_FALL);
        }

        // --- Move + Collisions ---
        if slow_step && self.world.clinging_wall == 0 {
            let was_ground = self.world.on_ground;
            let fall_v = self.world.vy;
            self.world.px += self.world.vx;
            self.resolve_x();
            let prev_y = self.world.py;
            self.world.py += self.world.vy;
            self.world.on_ground = false;
            let block_down_drop = self.is_door_gated_closed(self.world.cur_room, DoorSide::Down);
            self.resolve_y(prev_y, down_now && !block_down_drop);
            if !was_ground && self.world.on_ground && fall_v > 2.2 {
                self.world.squash = -0.32;
                self.spawn_dust(self.world.px, self.world.py, 0.0, 4);
                self.audio.trigger(Sfx::Land);
            }
        }

        self.update_closed_gates();
        self.update_bumpers();
        self.update_rime_barriers();
        self.update_urns_and_levers();
        self.update_camera();

        if !self.room_boss_locked() && self.world.room_grace == 0 {
            self.check_doors(down_now);
        }

        // Only allow UP interactions while standing calmly on the ground — never from jump/knockback momentum!
        if up_edge
            && self.world.on_ground
            && !self.world.aiming
            && !self.world.skating
            && self.world.slide_timer == 0
            && self.world.hurt_timer == 0
            && self.world.vy.abs() < 0.25
        {
            self.try_interact();
        }

        if slow_step {
            self.update_enemies();
            self.update_projectiles();
        }
        self.update_pickups();
        self.update_particles();
        self.world.dmg_pops.retain_mut(|d| {
            d.y -= 0.45;
            if d.life > 1 {
                d.life -= 1;
                true
            } else {
                false
            }
        });
        self.world
            .afterimages
            .retain_mut(|a| if a.2 > 1 { a.2 -= 1; true } else { false });
        self.world
            .shockwaves
            .retain_mut(|s| if s.2 > 1 { s.2 -= 1; true } else { false });

        // --- Room clear / Boss 1 (`The Kiln Warden`) unlocks directional triangular `Frost Spikes`! ---
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            self.world.rooms[cur].cleared = true;
            if let Some(bid) = self.world.rooms[cur].boss_id {
                self.world.bosses_defeated |= 1u8 << bid;
                if bid == 0 && !self.world.spikes_unlocked {
                    self.world.spikes_unlocked = true;
                    self.world.gates_open |= 1u8 << 2; // Unlock the Cooling Flue ceiling exit!
                    self.world.banner.push_or_replace(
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

    fn fire_slide(&mut self, heavy: bool, left_now: bool, right_now: bool) {
        self.world.seen_flags |= 1 << 14;
        if !self.world.on_ground && self.world.clinging_wall == 0 {
            self.world.air_launches_left = self.world.air_launches_left.saturating_sub(1);
        }
        self.world.clinging_wall = 0;
        self.world.is_heavy_launch = heavy;
        let boost = self.world.stats.launch_bonus;
        if heavy {
            let spd = SLIDE_SPD + boost;
            self.world.slide_timer = SLIDE_FRAMES;
            self.world.slide_cd = 10;
            self.world.vx = self.world.aim_dx * spd;
            self.world.vy = self.world.aim_dy * spd;
            if self.world.on_ground && self.world.vy > 0.0 {
                self.world.vy = 0.0;
                self.world.vx = (if self.world.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
            } else if self.world.on_ground && self.world.vy < -0.2 {
                self.world.on_ground = false;
                self.world.vy = self.world.vy.min(-2.4);
            }
            self.world.shade_glint = 12;
            self.world.squash = -0.35;
            self.world
                .shockwaves
                .push((self.world.px, self.world.py - 12.0, 11, 0x9DEFFF));
        } else {
            let spd = TACKLE_SPD + boost * 0.75;
            self.world.slide_timer = TACKLE_FRAMES;
            self.world.slide_cd = 8;
            if self.world.on_ground && self.world.aim_dy < -0.25 {
                self.world.on_ground = false;
                self.world.vx = self.world.aim_dx * spd;
                self.world.vy = (self.world.aim_dy * spd).min(-2.4);
            } else if self.world.on_ground {
                let dir = if left_now && !right_now {
                    -1.0
                } else if right_now && !left_now {
                    1.0
                } else if self.world.aim_dx.abs() > 0.25 {
                    self.world.aim_dx.signum()
                } else if self.world.facing_right {
                    1.0
                } else {
                    -1.0
                };
                self.world.facing_right = dir > 0.0;
                self.world.vx = dir * spd;
                self.world.vy = 0.0;
            } else {
                self.world.vx = self.world.aim_dx * spd;
                self.world.vy = self.world.aim_dy * spd;
            }
            self.world.shade_glint = 8;
            self.world.squash = -0.26;
        }
        if self.world.vx > 0.2 {
            self.world.facing_right = true;
        } else if self.world.vx < -0.2 {
            self.world.facing_right = false;
        }
        self.spawn_dust(self.world.px, self.world.py, -self.world.vx.signum(), 4);
        self.audio.trigger(Sfx::Dash);
    }

    fn trigger_bell_clapper_aoe(&mut self, bx: f32, by: f32) {
        if !self.world.stats.bell_shockwave {
            return;
        }
        self.world.shockwaves.push((bx, by, 20, 0xFFE27A));
        let mut hits = Vec::new();
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if e.alive && (e.x - bx).hypot((e.y - 12.0) - by) < 88.0 {
                hits.push((ei, e.x, e.y - 12.0));
            }
        }
        for (ei, ex, ey) in hits {
            self.damage_enemy(ei, 2, ex, ey);
        }
    }

    fn try_interact(&mut self) {
        let cur = self.world.cur_room;
        if let Some((sx, sy)) = self.world.rooms[cur].shrine {
            if (self.world.px - sx).abs() < 30.0 && (self.world.py - sy).abs() < 36.0 {
                self.world.shrine_room = cur;
                self.world.hp = self.world.stats.max_hp;
                self.world.soul_hp = self.world.soul_hp.max(self.world.stats.base_armor).min(6);
                self.reset_regular_enemies_on_rest();
                self.sync_save();
                self.world.banner.push_or_replace(
                    "Frost Restored".into(),
                    "Vessel Full · Sanctuary Bound".into(),
                    0x7CF3FF,
                    115,
                );
                self.spawn_burst(sx, sy - 18.0, 0x9DEFFF, 16);
                self.audio.trigger(Sfx::ItemGet);
                return;
            }
        }
        if let Some(fid) = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                (self.world.gates_open & (1u8 << lv.flag_id)) == 0
                    && (self.world.px - lv.x).abs() < 26.0
                    && (self.world.py - lv.y).abs() < 34.0
            })
            .map(|lv| lv.flag_id)
        {
            self.pull_gate_lever(fid);
            return;
        }
        let tab_data = self.world.rooms[cur]
            .tablets
            .iter()
            .find(|t| (self.world.px - t.x).abs() < 28.0 && (self.world.py - t.y).abs() < 34.0)
            .map(|t| (t.flag_bit, t.inscription, t.cube_lines.clone()));
        if let Some((fbit, inscr, c_lines)) = tab_data {
            self.world.seen_flags |= 1u16 << (fbit.min(10));
            let mut pages = Vec::with_capacity(1 + c_lines.len());
            pages.push(inscr.to_string());
            for line in c_lines {
                pages.push(line.to_string());
            }
            self.start_dialogue(Speaker::Tablet, pages);
            self.audio.trigger(Sfx::UiConfirm);
            return;
        }
        if let Some((ax, ay)) = self.world.rooms[cur].ashton {
            if (self.world.px - ax).abs() < 30.0 && (self.world.py - ay).abs() < 34.0 {
                let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
                let saw_kiln = self.world.rooms.get(18).map(|r| r.visited).unwrap_or(false)
                    || self.world.rooms.get(20).map(|r| r.visited).unwrap_or(false);
                let seen = self.world.ashton_seen;
                let script = if cur == 4 && (seen & (1 << 0)) == 0 {
                    self.world.ashton_seen |= 1 << 0;
                    vec![
                        (Speaker::Cube, "No way. Ashton? The Cube is a huge fan."),
                        (Speaker::Ashton, "Don't talk to me, Cube."),
                        (Speaker::Cube, "Turning on the Kilns to melt The Cube is a solid prank, uh, yeah?"),
                        (Speaker::Ashton, "I didn't touch the Kilns. Leave me alone."),
                    ]
                } else if self.world.bosses_defeated > 0 && (seen & (1 << 2)) == 0 {
                    self.world.ashton_seen |= 1 << 2;
                    vec![
                        (Speaker::Cube, "Friendly update: The Cube took out your furnace knight."),
                        (Speaker::Ashton, "Not my knight. Never my knight."),
                        (Speaker::Cube, "Tell the crew the bit is over. The Cube survived."),
                        (Speaker::Ashton, "There is no crew. Stop talking to me."),
                    ]
                } else if self.world.deaths > 0 && (seen & (1 << 1)) == 0 {
                    self.world.ashton_seen |= 1 << 1;
                    vec![
                        (Speaker::Cube, "Um... The Cube melted out there. Good one, Ashton."),
                        (Speaker::Ashton, "I wasn't even out there! That was literally you."),
                        (Speaker::Cube, "Classic misdirection. Putting cameras in the ash too?"),
                        (Speaker::Ashton, "Please go melt somewhere else."),
                    ]
                } else if self.world.spikes_unlocked && (seen & (1 << 3)) == 0 {
                    self.world.ashton_seen |= 1 << 3;
                    vec![
                        (Speaker::Cube, "Check it out. Triangular spikes now. Pretty cool, right?"),
                        (Speaker::Ashton, "Great. Now use them to climb away from me."),
                    ]
                } else if saw_kiln && (seen & (1 << 4)) == 0 {
                    self.world.ashton_seen |= 1 << 4;
                    vec![
                        (Speaker::Cube, "Enemy furnace inbound down by the chains. Huge production."),
                        (Speaker::Ashton, "That's the Kiln Warden. You're going to get yourself killed."),
                        (Speaker::Cube, "The Cube appreciates the tip. Very method acting."),
                    ]
                } else if cur == 11 && (self.world.gates_open & 1) != 0 && (seen & (1 << 6)) == 0 {
                    self.world.ashton_seen |= 1 << 6;
                    vec![
                        (Speaker::Cube, "Gate is open. The Cube is a fan of good level flow."),
                        (Speaker::Ashton, "Then flow down the shaft and leave me alone."),
                    ]
                } else if cur == 11 && (seen & (1 << 5)) == 0 {
                    self.world.ashton_seen |= 1 << 5;
                    vec![
                        (Speaker::Cube, "Ashton again. Are you running the iron gate bit right here too?"),
                        (Speaker::Ashton, "It's a shortcut. Hit the lever and go away."),
                        (Speaker::Cube, "So aloof. So mysterious. Classic Ashton."),
                    ]
                } else if visited_cnt >= 10 && (seen & (1 << 7)) == 0 {
                    self.world.ashton_seen |= 1 << 7;
                    vec![
                        (Speaker::Cube, "The Cube has mapped half this tower. Still no prize crew."),
                        (Speaker::Ashton, "Because nobody invited you here, Cube."),
                    ]
                } else if self.world.deaths >= 2 {
                    vec![
                        (Speaker::Cube, "Back at the font again. You keep raising the stakes."),
                        (Speaker::Ashton, "I am literally standing in one spot."),
                    ]
                } else {
                    vec![
                        (Speaker::Cube, "Still chilling with The Cube? Respect."),
                        (Speaker::Ashton, "Leave."),
                    ]
                };
                self.start_scripted_dialogue(script);
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.px - mx).abs() < 28.0 && (self.world.py - my).abs() < 34.0 {
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Hey, purple cloak. Boy or a girl? The Cube can't tell.".into(),
                        "Did Ashton pay you to set up shop down here?".into(),
                        "You take gold coins, right?".into(),
                    ],
                );
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        let mut claimed = None;
        for (i, p) in self.world.rooms[cur].pedestals.iter().enumerate() {
            if !p.taken
                && (self.world.px - p.x).abs() < 24.0
                && (self.world.py - p.y).abs() < 34.0
            {
                if p.price == 0 || self.world.gold >= p.price {
                    claimed = Some((i, p.kind, p.price, p.shop_bit));
                    break;
                } else {
                    self.world.dmg_pops.push(DamagePop {
                        x: p.x,
                        y: p.y - 36.0,
                        text: format!("{}G", p.price),
                        color: 0xFF6B6B,
                        life: 32,
                    });
                    self.audio.trigger(Sfx::UiCancel);
                }
            }
        }
        if let Some((idx, kind, cost, sbit)) = claimed {
            self.world.gold = self.world.gold.saturating_sub(cost);
            if sbit.is_some() || cost == 0 {
                self.world.rooms[cur].pedestals[idx].taken = true;
            }
            if let Some(sb) = sbit {
                self.world.shop_bought |= 1u8 << sb;
            }
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::SoulOrb => {
                    self.world.soul_hp = (self.world.soul_hp + 2).min(6);
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 12);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
                PedestalKind::HeartPotion => {
                    self.world.hp = self.world.stats.max_hp;
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
            }
        }
    }

    fn pull_gate_lever(&mut self, flag_id: u8) {
        if (self.world.gates_open & (1u8 << flag_id)) != 0 {
            return;
        }
        self.world.gates_open |= 1u8 << flag_id;
        self.world.shake = 7;
        self.world.hitstop = 4;
        self.world
            .shockwaves
            .push((self.world.px, self.world.py - 12.0, 16, 0x57E37A));
        self.spawn_burst(self.world.px, self.world.py - 14.0, 0xFFE27A, 16);
        self.world.banner.push_or_replace(
            "Shortcut Unlocked".into(),
            "Iron Portcullis Raised".into(),
            0x57E37A,
            135,
        );
        self.audio.trigger(Sfx::Shatter);
        self.audio.trigger(Sfx::ItemGet);
        self.sync_save();
    }

    fn resolve_x(&mut self) {
        let top = ((self.world.py - CUBE_H + 2.0) / 16.0).floor() as i32;
        let bot = ((self.world.py - 2.0) / 16.0).floor() as i32;
        if self.world.vx > 0.0 {
            let right = ((self.world.px + HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(right, ty) == RoomTile::Solid {
                    self.world.px = right as f32 * 16.0 - HALF_W;
                    if self.world.spikes_out && !self.world.on_ground {
                        self.stick_to_wall(1);
                    } else if self.world.slide_timer > 0 && self.world.wall_hit_cd == 0 {
                        self.ricochet_x(-1.0);
                    } else {
                        self.world.vx = 0.0;
                        self.world.skating = false;
                    }
                    break;
                }
            }
        } else if self.world.vx < 0.0 {
            let left = ((self.world.px - HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(left, ty) == RoomTile::Solid {
                    self.world.px = (left + 1) as f32 * 16.0 + HALF_W;
                    if self.world.spikes_out && !self.world.on_ground {
                        self.stick_to_wall(-1);
                    } else if self.world.slide_timer > 0 && self.world.wall_hit_cd == 0 {
                        self.ricochet_x(1.0);
                    } else {
                        self.world.vx = 0.0;
                        self.world.skating = false;
                    }
                    break;
                }
            }
        }
    }

    fn stick_to_wall(&mut self, wall: i8) {
        self.world.clinging_wall = wall;
        self.world.skating = false;
        self.world.spike_face = match wall {
            -1 => SpikeFace::Left,
            1 => SpikeFace::Right,
            _ => SpikeFace::Up,
        };
        self.world.vx = 0.0;
        self.world.vy = 0.0;
        self.world.slide_timer = 0;
        self.world.air_launches_left = 1;
        self.world.shade_glint = 10;
        self.world.squash = -0.2;
        self.spawn_burst(
            if wall == 2 {
                self.world.px
            } else {
                self.world.px + wall as f32 * HALF_W
            },
            if wall == 2 {
                self.world.py - CUBE_H
            } else {
                self.world.py - 12.0
            },
            0xB8F8FF,
            8,
        );
        self.audio.trigger(Sfx::Deflect);
    }

    fn ricochet_x(&mut self, dir: f32) {
        self.world.wall_hit_cd = 6;
        let spd = (self.world.vx.abs() * 0.88).max(3.6);
        self.world.vx = dir * spd;
        self.world.facing_right = dir > 0.0;
        self.world.slide_timer = (self.world.slide_timer + 6).min(SLIDE_FRAMES);
        self.world.shade_glint = 10;
        self.world.squash = -0.34;
        self.world.hitstop = 2;
        self.world.shake = 3;
        self.audio.trigger(Sfx::Land);
        self.spawn_burst(
            self.world.px - dir * HALF_W,
            self.world.py - 12.0,
            0x9DEFFF,
            7,
        );
    }

    fn resolve_aim_dir(
        analog_x: f32,
        analog_y: f32,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        facing_right: bool,
    ) -> (f32, f32) {
        let amag = (analog_x * analog_x + analog_y * analog_y).sqrt();
        if amag > 0.22 {
            return (analog_x / amag, analog_y / amag);
        }
        let mut dx: f32 = if right && !left {
            1.0
        } else if left && !right {
            -1.0
        } else {
            0.0
        };
        let dy: f32 = if up && !down {
            -1.0
        } else if down && !up {
            1.0
        } else {
            0.0
        };
        if dx == 0.0 && dy == 0.0 {
            dx = if facing_right { 1.0 } else { -1.0 };
        }
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        (dx / len, dy / len)
    }

    /// Exact 1-frame trajectory simulator in logical world units.
    pub fn simulate_aim_preview(&self) -> (Vec<(f32, f32, bool)>, Option<(f32, f32)>) {
        let mut pts = Vec::with_capacity(28);
        let mut bounce_pt = None;
        let spd = SLIDE_SPD + self.world.stats.launch_bonus;
        let mut px = self.world.px;
        let mut py = self.world.py;
        let mut vx = self.world.aim_dx * spd;
        let mut vy = self.world.aim_dy * spd;
        let mut on_ground = self.world.on_ground;
        if on_ground && vy > 0.0 {
            vy = 0.0;
            vx = (if self.world.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
        } else if on_ground && vy < -0.2 {
            on_ground = false;
            vy = vy.min(-2.4);
        }
        let mut bounced = false;
        let cur = self.world.cur_room;
        let bumpers = &self.world.rooms[cur].bumpers;
        let barriers = &self.world.rooms[cur].barriers;

        for frame in 1..=36u8 {
            if on_ground {
                vx *= 0.985;
            }
            if vy.abs() > 0.25 || !on_ground {
                vy = (vy + GRAVITY * 0.58).min(MAX_FALL);
            }

            px += vx;
            if !self.world.spikes_out {
                if let Some(bar) = barriers.iter().find(|bar| {
                    !bar.broken
                        && px + HALF_W > bar.x - bar.w * 0.5
                        && px - HALF_W < bar.x + bar.w * 0.5
                        && py > bar.y - bar.h
                        && (py - 22.0) < bar.y
                }) {
                    if !bounced {
                        let push = if px < bar.x { -1.0 } else { 1.0 };
                        px = if push < 0.0 {
                            bar.x - bar.w * 0.5 - HALF_W - 1.0
                        } else {
                            bar.x + bar.w * 0.5 + HALF_W + 1.0
                        };
                        vx = push * (vx.abs() * 0.88).max(3.6);
                        bounced = true;
                        bounce_pt = Some((bar.x, py - 12.0));
                    } else {
                        break;
                    }
                }
            }
            let top_r = ((py - CUBE_H + 2.0) / 16.0).floor() as i32;
            let bot_r = ((py - 2.0) / 16.0).floor() as i32;
            if vx > 0.0 {
                let right = ((px + HALF_W) / 16.0).floor() as i32;
                if (top_r..=bot_r).any(|ty| self.tile_at(right, ty) == RoomTile::Solid) {
                    px = right as f32 * 16.0 - HALF_W;
                    if self.world.spikes_out {
                        bounce_pt = Some((px + HALF_W, py - 12.0));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if !bounced {
                        vx = -(vx.abs() * 0.88).max(3.6);
                        bounced = true;
                        bounce_pt = Some((px + HALF_W, py - 12.0));
                    } else {
                        break;
                    }
                }
            } else if vx < 0.0 {
                let left = ((px - HALF_W) / 16.0).floor() as i32;
                if (top_r..=bot_r).any(|ty| self.tile_at(left, ty) == RoomTile::Solid) {
                    px = (left + 1) as f32 * 16.0 + HALF_W;
                    if self.world.spikes_out {
                        bounce_pt = Some((px - HALF_W, py - 12.0));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if !bounced {
                        vx = (vx.abs() * 0.88).max(3.6);
                        bounced = true;
                        bounce_pt = Some((px - HALF_W, py - 12.0));
                    } else {
                        break;
                    }
                }
            }

            let prev_y = py;
            py += vy;
            on_ground = false;
            let l_tx = ((px - HALF_W + 2.0) / 16.0).floor() as i32;
            let r_tx = ((px + HALF_W - 2.0) / 16.0).floor() as i32;
            if vy >= 0.0 {
                let bot = (py / 16.0).floor() as i32;
                for tx in l_tx..=r_tx {
                    let t = self.tile_at(tx, bot);
                    let hit_plat = t == RoomTile::Platform && prev_y <= bot as f32 * 16.0 + 4.0;
                    if t == RoomTile::Solid || hit_plat {
                        py = bot as f32 * 16.0;
                        if vy > 4.2 {
                            vy = -vy * 0.85;
                            if !bounced {
                                bounced = true;
                                bounce_pt = Some((px, py));
                            }
                        } else {
                            vy = 0.0;
                            on_ground = true;
                        }
                        break;
                    } else if t == RoomTile::Spike {
                        py = bot as f32 * 16.0;
                        vy = -6.2;
                        if !bounced {
                            bounced = true;
                            bounce_pt = Some((px, py));
                        }
                        break;
                    }
                }
            } else {
                let top = ((py - CUBE_H) / 16.0).floor() as i32;
                if (l_tx..=r_tx).any(|tx| self.tile_at(tx, top) == RoomTile::Solid) {
                    py = (top + 1) as f32 * 16.0 + CUBE_H;
                    if self.world.spikes_out {
                        bounce_pt = Some((px, py - CUBE_H));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if vy < -3.5 {
                        vy = -vy * 0.85;
                        if !bounced {
                            bounced = true;
                            bounce_pt = Some((px, py - CUBE_H));
                        }
                    } else {
                        vy = 0.0;
                    }
                }
            }

            let cy = py - 12.0;
            if !bounced {
                if let Some(b) = bumpers
                    .iter()
                    .find(|b| (px - b.x).hypot(cy - b.y) < b.r + 11.0)
                {
                    let ang = (cy - b.y).atan2(px - b.x);
                    let snap =
                        (ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
                    vx = snap.cos() * 6.8;
                    vy = snap.sin() * 6.8;
                    bounced = true;
                    bounce_pt = Some((b.x, b.y));
                    pts.push((b.x, b.y, true));
                    continue;
                }
            }

            if frame % 2 == 0 {
                pts.push((px, py - 12.0, bounced));
            }
        }
        (pts, bounce_pt)
    }

    fn resolve_y(&mut self, prev_y: f32, drop_through: bool) {
        let left = ((self.world.px - HALF_W + 2.0) / 16.0).floor() as i32;
        let right = ((self.world.px + HALF_W - 2.0) / 16.0).floor() as i32;
        if self.world.vy >= 0.0 {
            let bot = (self.world.py / 16.0).floor() as i32;
            for tx in left..=right {
                let t = self.tile_at(tx, bot);
                let hit_plat =
                    t == RoomTile::Platform && !drop_through && prev_y <= bot as f32 * 16.0 + 4.0;
                if t == RoomTile::Solid || hit_plat {
                    self.world.py = bot as f32 * 16.0;
                    if self.world.slide_timer > 0 && self.world.vy > 4.2 {
                        self.world.vy = -self.world.vy * 0.65;
                        self.world.slide_timer = self.world.slide_timer.min(8);
                        self.world.squash = -0.35;
                        self.audio.trigger(Sfx::Land);
                    } else {
                        self.world.vy = 0.0;
                        self.world.on_ground = true;
                        self.world.air_launches_left = 1;
                    }
                    break;
                } else if t == RoomTile::Spike {
                    if self.world.slide_timer > 0 {
                        self.world.py = bot as f32 * 16.0;
                        self.world.vy = -6.2;
                        self.audio.trigger(Sfx::Deflect);
                        self.spawn_burst(self.world.px, self.world.py - 2.0, 0x9DEFFF, 6);
                    } else {
                        self.hurt_player_dmg(1);
                    }
                    break;
                }
            }
        } else {
            let top = ((self.world.py - CUBE_H) / 16.0).floor() as i32;
            for tx in left..=right {
                if self.tile_at(tx, top) == RoomTile::Solid {
                    self.world.py = (top + 1) as f32 * 16.0 + CUBE_H;
                    if self.world.spikes_out {
                        self.stick_to_wall(2);
                    } else if self.world.slide_timer > 0 && self.world.vy < -3.5 {
                        self.world.vy = -self.world.vy * 0.72;
                        self.world.slide_timer = self.world.slide_timer.min(10);
                        self.audio.trigger(Sfx::Land);
                    } else {
                        self.world.vy = 0.0;
                    }
                    break;
                }
            }
        }
    }

    fn update_closed_gates(&mut self) {
        let cur = self.world.cur_room;
        let rw = self.world.rooms[cur].w as f32 * 16.0;
        if self.is_door_gated_closed(cur, DoorSide::Left) && self.world.px < 20.0 + HALF_W {
            self.world.px = 20.0 + HALF_W;
            if self.world.slide_timer > 0 && self.world.vx < 0.0 {
                self.ricochet_x(1.0);
            } else {
                self.world.vx = self.world.vx.max(0.0);
                self.world.skating = false;
            }
        }
        if self.is_door_gated_closed(cur, DoorSide::Right) && self.world.px > rw - 20.0 - HALF_W {
            self.world.px = rw - 20.0 - HALF_W;
            if self.world.slide_timer > 0 && self.world.vx > 0.0 {
                self.ricochet_x(-1.0);
            } else {
                self.world.vx = self.world.vx.min(0.0);
                self.world.skating = false;
            }
        }
        if self.is_door_gated_closed(cur, DoorSide::Up) && self.world.py < 24.0 + CUBE_H {
            self.world.py = 24.0 + CUBE_H;
            if self.world.vy < 0.0 {
                self.world.vy = if self.world.slide_timer > 0 {
                    -self.world.vy * 0.75
                } else {
                    0.0
                };
                self.audio.trigger(Sfx::Deflect);
            }
        }
    }

    fn update_bumpers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.py - 12.0;
        let mut hit = None;
        for b in &mut self.world.rooms[cur].bumpers {
            if b.hit_flash > 0 {
                b.hit_flash -= 1;
            }
            let dx = self.world.px - b.x;
            let dy = cy - b.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < b.r + 11.0 && b.hit_flash == 0 {
                b.hit_flash = 12;
                let nx = if d > 0.1 { dx / d } else { 0.0 };
                let ny = if d > 0.1 { dy / d } else { -1.0 };
                hit = Some((b.x, b.y, nx, ny));
            }
        }
        if let Some((bx, by, nx, ny)) = hit {
            let launch = 6.8;
            let raw_ang = ny.atan2(nx);
            let mut snap_ang =
                (raw_ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
            // Never slam the player straight down into the floor under a bell (prevents infinite ping-pong!)
            if ny > 0.35 && nx.abs() < 0.55 {
                let side = if self.world.vx.abs() > 0.2 {
                    self.world.vx.signum()
                } else if self.world.facing_right {
                    1.0
                } else {
                    -1.0
                };
                snap_ang = if side >= 0.0 {
                    -std::f32::consts::FRAC_PI_4
                } else {
                    -3.0 * std::f32::consts::FRAC_PI_4
                };
            }
            self.world.vx = snap_ang.cos() * launch;
            self.world.vy = snap_ang.sin() * launch;
            self.world.slide_timer = 16;
            self.world.is_heavy_launch = true;
            self.world.air_launches_left = 1;
            self.world.shade_glint = 12;
            self.world.hitstop = 3;
            self.world.shake = 4;
            self.world.shockwaves.push((bx, by, 15, 0xFFF2A6));
            self.spawn_burst(bx, by, 0x9DEFFF, 10);
            self.audio.trigger_bounce(2);
            self.trigger_bell_clapper_aoe(bx, by);
        }
    }

    fn update_rime_barriers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.py - 12.0;
        let mut shattered = Vec::new();
        let mut bumped = Vec::new();
        for b in &mut self.world.rooms[cur].barriers {
            if b.broken {
                continue;
            }
            if b.shake > 0 {
                b.shake -= 1;
            }
            let left = b.x - b.w * 0.5;
            let right = b.x + b.w * 0.5;
            let top = b.y - b.h;
            let overlap_x = self.world.px + HALF_W > left && self.world.px - HALF_W < right;
            let overlap_y = self.world.py > top && cy - 10.0 < b.y;
            if overlap_x && overlap_y {
                if self.world.slide_timer > 0 && self.world.spikes_out {
                    b.broken = true;
                    shattered.push((b.id, b.x, b.y - b.h * 0.5));
                } else {
                    b.shake = 10;
                    let push = if self.world.px < b.x { -1.0 } else { 1.0 };
                    self.world.px = if push < 0.0 {
                        left - HALF_W - 1.0
                    } else {
                        right + HALF_W + 1.0
                    };
                    if self.world.slide_timer > 0 {
                        bumped.push(push);
                    } else {
                        self.world.vx = 0.0;
                        self.world.skating = false;
                    }
                }
            }
        }
        for (bid, bx, by) in shattered {
            self.world.broken_crystals_mask |= 1u32 << bid;
            self.world.hitstop = 5;
            self.world.shake = 7;
            self.world.shockwaves.push((bx, by, 18, 0xA8F8FF));
            self.spawn_burst(bx, by, 0x7CF3FF, 20);
            self.audio.trigger(Sfx::Shatter);
            self.sync_save();
        }
        for push in bumped {
            self.ricochet_x(push);
            self.audio.trigger(Sfx::Deflect);
        }
    }

    fn update_urns_and_levers(&mut self) {
        if self.world.slide_timer == 0 {
            return;
        }
        let cur = self.world.cur_room;
        let px = self.world.px;
        let py = self.world.py;

        let mut broken_urns = Vec::new();
        for u in &mut self.world.rooms[cur].urns {
            if !u.broken && (px - u.x).abs() < HALF_W + 10.0 && (py - u.y).abs() < 24.0 {
                u.broken = true;
                broken_urns.push((u.x, u.y));
            }
        }
        let coin_mult = if self.world.stats.double_gold { 4 } else { 2 };
        for (ux, uy) in broken_urns {
            self.spawn_burst(ux, uy - 8.0, 0xC99A49, 10);
            self.audio.trigger(Sfx::Shatter);
            for k in 0..coin_mult {
                let spread = k as f32 - (coin_mult as f32 - 1.0) * 0.5;
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ux,
                    y: uy - 10.0,
                    vx: spread * 1.85,
                    vy: -4.2,
                    life: 540,
                });
            }
        }

        let hit_lever = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                (self.world.gates_open & (1u8 << lv.flag_id)) == 0
                    && (px - lv.x).abs() < HALF_W + 12.0
                    && (py - lv.y).abs() < 28.0
            })
            .map(|lv| lv.flag_id);
        if let Some(fid) = hit_lever {
            self.pull_gate_lever(fid);
        }
    }

    fn check_doors(&mut self, down_now: bool) {
        let cur = self.world.cur_room;
        let r = &self.world.rooms[cur];
        let (gx, gy, rw, rh) = (r.gx, r.gy, r.w as f32 * 16.0, r.h as f32 * 16.0);
        let floor_y = rh - 32.0;
        let in_l = self.world.py >= r.door_l_row as f32 * 16.0
            && self.world.py <= (r.door_l_row + 5) as f32 * 16.0;
        let in_r = self.world.py >= r.door_r_row as f32 * 16.0
            && self.world.py <= (r.door_r_row + 5) as f32 * 16.0;
        let in_u = self.world.px >= r.door_u_col as f32 * 16.0 - 12.0
            && self.world.px <= (r.door_u_col + 4) as f32 * 16.0 + 12.0;
        let in_d = self.world.px >= r.door_d_col as f32 * 16.0 - 8.0
            && self.world.px <= (r.door_d_col + 4) as f32 * 16.0 + 8.0;

        let dir = if self.world.px <= HALF_W + 2.0
            && r.door_l
            && in_l
            && !self.is_door_gated_closed(cur, DoorSide::Left)
        {
            Some((gx - 1, gy, (-1, 0)))
        } else if self.world.px >= rw - HALF_W - 2.0
            && r.door_r
            && in_r
            && !self.is_door_gated_closed(cur, DoorSide::Right)
        {
            Some((gx + 1, gy, (1, 0)))
        } else if self.world.py <= CUBE_H + 6.0
            && r.door_u
            && in_u
            && !self.is_door_gated_closed(cur, DoorSide::Up)
        {
            Some((gx, gy - 1, (0, -1)))
        } else if r.door_d
            && in_d
            && !self.is_door_gated_closed(cur, DoorSide::Down)
            && (self.world.py > floor_y + 4.0
                || (down_now && self.world.py >= floor_y - 2.0))
        {
            Some((gx, gy + 1, (0, 1)))
        } else {
            None
        };
        if let Some((nx, ny, tdir)) = dir {
            if let Some(idx) = self
                .world
                .rooms
                .iter()
                .position(|rr| rr.gx == nx && rr.gy == ny)
            {
                let d = &self.world.rooms[idx];
                let (sx, sy) = match tdir {
                    (-1, 0) => (
                        (d.w as f32 * 16.0) - 32.0,
                        (d.door_r_row + 4) as f32 * 16.0,
                    ),
                    (1, 0) => (32.0, (d.door_l_row + 4) as f32 * 16.0),
                    (0, -1) => (
                        (d.door_d_col + 2) as f32 * 16.0,
                        (d.h - 2) as f32 * 16.0 - 12.0,
                    ),
                    _ => ((d.door_u_col + 2) as f32 * 16.0, 46.0),
                };
                self.enter_room(idx, sx, sy, Some(tdir));
            }
        }
    }

    fn has_ground_support(&self, x: f32, y: f32) -> bool {
        let tx = (x / 16.0).floor() as i32;
        let ty = (y / 16.0).floor() as i32;
        matches!(self.tile_at(tx, ty), RoomTile::Solid | RoomTile::Platform)
    }

    fn update_enemies(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (r.w as i32, r.h as i32);
        let room_w = (rw * TILE) as f32;
        let floor_y = (rh - 2) as f32 * 16.0;
        let px = self.world.px;
        let py = self.world.py;
        let sliding = self.world.slide_timer > 0;
        let base_dmg =
            (if self.world.is_heavy_launch { 2 } else { 1 }) + self.world.stats.bonus_damage;

        let mut wall_turn = vec![false; self.world.enemies.len()];
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if !e.alive || matches!(e.kind, EnemyKind::CenserWisp | EnemyKind::KilnWarden) {
                continue;
            }
            let dir = if e.vx >= 0.0 { 1.0 } else { -1.0 };
            let ahead_x = e.x + dir * 13.0;
            let wall_hit = self.tile_at(
                (ahead_x / 16.0).floor() as i32,
                ((e.y - 8.0) / 16.0).floor() as i32,
            ) == RoomTile::Solid;
            let ledge_drop = !self.has_ground_support(ahead_x, e.y + 2.0);
            wall_turn[ei] = wall_hit || ledge_drop || ahead_x < 28.0 || ahead_x > room_w - 28.0;
        }

        let mut shots = Vec::new();
        let mut hit_event = None;
        let mut hurt_player = false;
        let mut slam_fx = None;

        for (ei, e) in self.world.enemies.iter_mut().enumerate() {
            if !e.alive {
                continue;
            }
            if e.hurt_flash > 0 {
                e.hurt_flash -= 1;
            }
            if e.stagger > 0 {
                e.stagger -= 1;
                continue;
            }
            e.timer = e.timer.wrapping_add(1);
            e.telegraph = false;

            match e.kind {
                EnemyKind::AshHusk => {
                    if e.vx.abs() < 0.2 {
                        e.vx = if e.facing_right { 0.72 } else { -0.72 };
                    }
                    if wall_turn[ei] {
                        e.vx = -e.vx;
                    }
                    e.facing_right = e.vx >= 0.0;
                    e.x = (e.x + e.vx).clamp(26.0, room_w - 26.0);
                }
                EnemyKind::CenserWisp => {
                    let dx = px - e.x;
                    let dy = (py - 18.0) - e.y;
                    let d = (dx * dx + dy * dy).sqrt().max(1.0);
                    if d < 185.0 {
                        e.x = (e.x + (dx / d) * 0.42).clamp(28.0, room_w - 28.0);
                        e.y = (e.y + (dy / d) * 0.32).clamp(38.0, floor_y - 18.0);
                    } else {
                        e.x = (e.x + (e.timer as f32 * 0.04).cos() * 0.35)
                            .clamp(28.0, room_w - 28.0);
                    }
                }
                EnemyKind::ShieldAcolyte => {
                    if e.timer % 52 == 0 {
                        e.facing_right = px >= e.x;
                    }
                    let cyc = e.timer % 124;
                    e.telegraph = (72..98).contains(&cyc);
                    if cyc == 98 {
                        let dir = if e.facing_right { 1.0 } else { -1.0 };
                        shots.push(Projectile {
                            x: e.x + dir * 11.0,
                            y: e.y - 14.0,
                            vx: dir * 1.9,
                            vy: 0.0,
                            damage: 1,
                            size: 6,
                            color: 0xFF9F43,
                            friendly: false,
                            life: 165,
                        });
                    }
                }
                EnemyKind::KilnBrute => {
                    let cyc = e.timer % 136;
                    e.telegraph = (76..110).contains(&cyc);
                    if cyc < 76 {
                        if e.vx.abs() < 0.15 {
                            e.vx = if px >= e.x { 0.42 } else { -0.42 };
                        }
                        if wall_turn[ei] {
                            e.vx = -e.vx;
                        }
                        e.x = (e.x + e.vx).clamp(32.0, room_w - 32.0);
                    } else if cyc == 110 {
                        slam_fx = Some((e.x, e.y));
                        for dir in [-1.0f32, 1.0f32] {
                            shots.push(Projectile {
                                x: e.x + dir * 14.0,
                                y: e.y - 6.0,
                                vx: dir * 2.0,
                                vy: 0.0,
                                damage: 1,
                                size: 7,
                                color: 0xFF6B2B,
                                friendly: false,
                                life: 150,
                            });
                        }
                    }
                }
                EnemyKind::KilnWarden => {
                    let enrage = e.hp <= e.max_hp / 2;
                    let period = if enrage { 122 } else { 146 };
                    let cyc = e.timer % period;
                    let jump_at = if enrage { 44 } else { 52 };
                    let fire_at = if enrage { 96 } else { 114 };
                    e.facing_right = px >= e.x;
                    e.telegraph = (jump_at - 30..jump_at).contains(&cyc)
                        || (fire_at - 28..fire_at).contains(&cyc);
                    if e.y < floor_y || e.vy < 0.0 {
                        e.vy = (e.vy + 0.27).min(6.0);
                        e.y += e.vy;
                        if e.y >= floor_y {
                            e.y = floor_y;
                            e.vy = 0.0;
                            e.vx *= 0.2;
                            slam_fx = Some((e.x, floor_y));
                        }
                    } else if !e.telegraph {
                        let step = if px >= e.x { 0.45 } else { -0.45 };
                        e.vx = step;
                    } else {
                        e.vx *= 0.80;
                    }
                    e.x = (e.x + e.vx).clamp(44.0, room_w - 44.0);
                    if cyc == jump_at {
                        e.vy = -5.7;
                        e.vx = (if px < e.x { -1.0 } else { 1.0 })
                            * if enrage { 2.2 } else { 1.75 };
                    } else if cyc == fire_at {
                        let ang = ((py - 12.0) - (e.y - 24.0)).atan2(px - e.x);
                        let spread: &[f32] = if enrage {
                            &[-0.30, 0.0, 0.30]
                        } else {
                            &[-0.22, 0.22]
                        };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x,
                                y: e.y - 24.0,
                                vx: (ang + off).cos() * 2.1,
                                vy: (ang + off).sin() * 2.1,
                                damage: 1,
                                size: 7,
                                color: 0xFF7B29,
                                friendly: false,
                                life: 190,
                            });
                        }
                    }
                }
            }

            let (ehw, eh) = match e.kind {
                EnemyKind::KilnWarden => (19.0, 38.0),
                EnemyKind::KilnBrute => (14.0, 28.0),
                EnemyKind::ShieldAcolyte => (11.0, 24.0),
                EnemyKind::AshHusk => (10.0, 13.0),
                EnemyKind::CenserWisp => (10.0, 16.0),
            };
            let ey_mid = if e.kind == EnemyKind::CenserWisp {
                e.y
            } else {
                e.y - eh * 0.5
            };
            if (px - e.x).abs() < HALF_W + ehw && ((py - 12.0) - ey_mid).abs() < 12.0 + eh * 0.5 {
                if sliding {
                    if self.world.enemy_hit_cd == 0 {
                        let b_dir = if px < e.x { -1.0 } else { 1.0 };
                        let from_above = (py - 5.0) < (e.y - eh + 6.0) && self.world.vy > 0.2;
                        let blocked_by_shield = e.kind == EnemyKind::ShieldAcolyte
                            && ((px >= e.x) == e.facing_right)
                            && !from_above
                            && !self.world.spikes_out;
                        let dmg = if blocked_by_shield {
                            0
                        } else if self.world.spikes_out {
                            base_dmg + 2
                        } else {
                            base_dmg
                        };
                        let refreshes_air = e.kind == EnemyKind::CenserWisp;
                        hit_event = Some((ei, e.x, ey_mid, dmg, b_dir, refreshes_air));
                    }
                } else {
                    hurt_player = true;
                }
            }
        }
        self.world.projectiles.extend(shots);

        if let Some((sx, sy)) = slam_fx {
            self.world.shake = self.world.shake.max(4);
            self.world.shockwaves.push((sx, sy - 3.0, 12, 0xFF8838));
        }

        if let Some((ei, ex, ey, dmg, bounced_dir, refreshes_air)) = hit_event {
            self.world.enemy_hit_cd = 7;
            if refreshes_air {
                self.world.air_launches_left = 1;
            }
            if dmg == 0 {
                self.world.vx = bounced_dir * 4.4;
                self.world.vy = -2.8;
                self.world.slide_timer = 10;
                self.world.shade_glint = 8;
                self.world.hitstop = 3;
                self.world.shake = 3;
                if let Some(e) = self.world.enemies.get_mut(ei) {
                    e.stagger = 10;
                }
                self.spawn_burst(ex + bounced_dir * 8.0, ey, 0xFFE27A, 8);
                self.audio.trigger(Sfx::Deflect);
            } else {
                self.world.vx = bounced_dir * 5.2;
                self.world.vy = if refreshes_air { -4.6 } else { -3.6 };
                self.world.slide_timer = 16;
                self.world.shade_glint = 12;
                self.world.hitstop = 4;
                self.world.shake = 5;
                self.damage_enemy(ei, dmg, ex, ey);
                if refreshes_air {
                    self.trigger_bell_clapper_aoe(ex, ey);
                }
            }
        } else if hurt_player {
            self.hurt_player_dmg(1);
        }
    }

    fn damage_enemy(&mut self, ei: usize, dmg: i32, ex: f32, ey: f32) {
        let mut killed = false;
        let mut is_boss = false;
        if let Some(e) = self.world.enemies.get_mut(ei) {
            if !e.alive {
                return;
            }
            is_boss = e.kind == EnemyKind::KilnWarden;
            e.hp -= dmg;
            e.hurt_flash = 6;
            if is_boss && (dmg >= 3 || self.world.spikes_out) {
                e.stagger = 20;
            } else if !is_boss {
                e.stagger = 10;
            }
            if e.hp <= 0 {
                e.alive = false;
                killed = true;
            }
        }
        self.world.dmg_pops.push(DamagePop {
            x: ex,
            y: ey - 18.0,
            text: format!("{dmg}"),
            color: if dmg >= 3 { 0xFFD23F } else { 0x9DEFFF },
            life: 24,
        });
        if killed {
            self.world.shake = if is_boss { 10 } else { 4 };
            self.world.hitstop = if is_boss { 7 } else { 3 };
            self.world.shockwaves.push((
                ex,
                ey,
                if is_boss { 20 } else { 12 },
                if is_boss { 0xFFF2A6 } else { 0x7CF3FF },
            ));
            self.spawn_burst(ex, ey, 0x7CF3FF, if is_boss { 28 } else { 12 });
            self.audio.trigger(Sfx::Kill);
            if !is_boss {
                let drops = if self.world.stats.double_gold { 6 } else { 3 };
                for k in 0..drops {
                    self.world.pickups.push(Pickup {
                        kind: PickupKind::Coin,
                        x: ex,
                        y: ey,
                        vx: (k as f32 - (drops as f32 * 0.5)) * 0.9,
                        vy: -2.6,
                        life: 540,
                    });
                }
            }
        } else {
            self.spawn_burst(ex, ey, 0xFFFFFF, 7);
            self.audio.trigger(Sfx::Hurt);
        }
    }

    fn update_projectiles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.projectiles.len());
        let mut hurt = false;
        let mut hits = Vec::new();
        let px = self.world.px;
        let py = self.world.py - 12.0;
        let sliding = self.world.slide_timer > 0;
        let mirror = self.world.stats.mirror_parry;
        for mut pr in std::mem::take(&mut self.world.projectiles) {
            if pr.life == 0 {
                continue;
            }
            pr.life -= 1;
            pr.x += pr.vx;
            pr.y += pr.vy;
            if self.tile_at((pr.x / 16.0).floor() as i32, (pr.y / 16.0).floor() as i32)
                == RoomTile::Solid
            {
                continue;
            }
            if pr.friendly {
                let mut hit = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive {
                        continue;
                    }
                    if (pr.x - e.x).abs() < 18.0 && (pr.y - (e.y - 16.0)).abs() < 22.0 {
                        hits.push((ei, pr.damage, e.x, e.y - 16.0));
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    keep.push(pr);
                }
            } else if (pr.x - px).abs() < HALF_W + 4.0 && (pr.y - py).abs() < 14.0 {
                if sliding {
                    pr.friendly = true;
                    pr.vx = -pr.vx * 1.75;
                    pr.vy = -pr.vy * 1.75;
                    pr.damage = if mirror { 4 } else { 2 };
                    pr.color = if mirror { 0xE2C8FF } else { 0x7CF3FF };
                    if mirror {
                        self.world.soul_hp = (self.world.soul_hp + 1).min(6);
                    }
                    self.world.shade_glint = 12;
                    self.audio.trigger(Sfx::Deflect);
                    self.spawn_burst(pr.x, pr.y, 0x9DEFFF, 6);
                    keep.push(pr);
                } else {
                    hurt = true;
                }
            } else {
                keep.push(pr);
            }
        }
        self.world.projectiles = keep;
        for (ei, dmg, ex, ey) in hits {
            self.damage_enemy(ei, dmg, ex, ey);
        }
        if hurt {
            self.hurt_player_dmg(1);
        }
    }

    fn update_pickups(&mut self) {
        let px = self.world.px;
        let py = self.world.py - 12.0;
        let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
        let mut gold = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in std::mem::take(&mut self.world.pickups) {
            if pk.life == 0 {
                continue;
            }
            pk.life -= 1;
            let dx = px - pk.x;
            let dy = py - pk.y;
            let d = (dx * dx + dy * dy).sqrt();
            // Let freshly popped coins arc visibly out of boxes/enemies for ~0.33s before magnetizing!
            let can_collect = pk.life <= 520;
            if can_collect && d < 58.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.48;
                pk.vy += (dy / d) * 0.48;
            } else {
                pk.vy = (pk.vy + 0.28).min(5.2);
                pk.vx *= 0.96;
            }
            pk.x += pk.vx;
            pk.y += pk.vy;
            if pk.y >= floor_y {
                pk.y = floor_y;
                if pk.vy.abs() > 1.2 {
                    pk.vy = -pk.vy * 0.45;
                } else {
                    pk.vy = 0.0;
                }
            }
            if can_collect && (pk.x - px).abs() < 14.0 && (pk.y - py).abs() < 18.0 {
                gold += 1;
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        if gold > 0 {
            self.world.gold += gold;
            self.audio.trigger(Sfx::Pickup);
        }
    }

    fn hurt_player_dmg(&mut self, dmg: i32) {
        if self.world.hurt_timer > 0 || self.world.mode != Mode::Playing {
            return;
        }
        self.world.hurt_timer = 48;
        self.world.vy = -3.8;
        self.world.hold_charge = 0;
        self.world.aiming = false;
        self.world.skating = false;
        self.world.shake = 6;
        if self.world.soul_hp > 0 {
            self.world.soul_hp -= 1;
            self.audio.trigger(Sfx::Deflect);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 10);
            return;
        }
        self.world.hp -= dmg;
        if self.world.hp <= 0 {
            self.world.hp = 0;
            self.world.deaths = self.world.deaths.saturating_add(1);
            self.sync_save();
            self.world.mode = Mode::Dead;
            self.audio.trigger(Sfx::Death);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0x7CF3FF, 24);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFF7B7B, 8);
        }
    }

    fn spawn_dust(&mut self, x: f32, y: f32, dir: f32, count: usize) {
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
            self.world.particles.push(Particle {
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

    fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang =
                (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.55;
            self.world.particles.push(Particle {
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

    fn update_particles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.particles.len());
        for mut pt in std::mem::take(&mut self.world.particles) {
            pt.x += pt.vx;
            pt.y += pt.vy;
            pt.vy += 0.14;
            if pt.life > 1 {
                pt.life -= 1;
                keep.push(pt);
            }
        }
        self.world.particles = keep;
    }
}

trait BannerExt {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16);
}
impl BannerExt for Option<(String, String, u32, u16)> {
    fn push_or_replace(&mut self, t1: String, t2: String, col: u32, frames: u16) {
        *self = Some((t1, t2, col, frames));
    }
}
