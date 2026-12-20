//! THE CUBE — pure-collision air-hockey Metroidvania simulation core.
//! Zero guns, zero staves: YOUR BODY IS THE WEAPON.
//! 3 buttons: JUMP (Z/Space/Cross), SLIDE/LAUNCH (X/Shift/Square/R1), PRISM/RE-VECTOR (C/Q/Triangle/L1).

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{SCREEN_H, SCREEN_W};
use crate::items::{ItemId, Stats};
use crate::rooms::{EnemyKind, PedestalKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{
    DamagePop, Dialogue, Enemy, Mode, Particle, Pickup, PickupKind, PlacedPrism, Projectile,
    Speaker, Transition, WorldState,
};
use crate::world::build_world;

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 7.4;
const JUMP_VEL: f32 = -6.9;
const WALK_SPD: f32 = 2.65;
const SLIDE_SPD: f32 = 6.2;
const SLIDE_FRAMES: u8 = 26;
const HALF_W: f32 = 10.0;
const CUBE_H: f32 = 24.0;

pub struct AmberGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
    pub meta: MetaSave,
    pub meta_dirty: bool,
    pub should_quit: bool,
    pub show_debug: bool,
    pub fb: Vec<u32>,
    pub(crate) prev_room_fb: Vec<u32>,
    pub(crate) cur_room_fb: Vec<u32>,
    pub(crate) transition: Option<Transition>,
}

impl AmberGame {
    pub fn new(sample_rate: u32, _seed: u64) -> Self {
        let mut g = Self {
            world: Self::init_world(Mode::Title),
            audio: ChiptuneEngine::new(sample_rate),
            meta: MetaSave::default(),
            meta_dirty: false,
            should_quit: false,
            show_debug: false,
            fb: vec![0; SCREEN_W * SCREEN_H],
            prev_room_fb: vec![0; SCREEN_W * SCREEN_H],
            cur_room_fb: vec![0; SCREEN_W * SCREEN_H],
            transition: None,
        };
        g.enter_room(0, 74.0, 240.0, None);
        g
    }

    pub fn player_screen_x(&self) -> f32 {
        self.world.px - self.world.cam_x
    }

    pub fn player_screen_y(&self) -> f32 {
        self.world.py - 12.0 - self.world.cam_y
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
        self.world = Self::init_world(if start_playing { Mode::Playing } else { Mode::Title });
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(0, 74.0, 240.0, None);
        if start_playing {
            self.world.fade_alpha = 256;
            self.world.fade_dir = -1;
            self.world.biomes_discovered = 1;
            self.world.seen_flags = 1;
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
        w.broken_crystals_mask = self.meta.broken_crystals_mask;
        w.prism_unlocked = self.meta.prism_unlocked;
        w.bosses_defeated = self.meta.bosses_defeated;
        w.gold = self.meta.gold;
        w.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.biomes_discovered = self.meta.biomes_discovered;
        w.seen_flags = self.meta.seen_flags;
        w.items = self.meta.items_vec();
        w.stats = Stats::from_items(&w.items);
        w.hp = w.stats.max_hp;
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
            for c in &mut r.crystals {
                if (w.broken_crystals_mask & (1u32 << c.id)) != 0 {
                    c.broken = true;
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
        self.meta.broken_crystals_mask = self.world.broken_crystals_mask;
        self.meta.prism_unlocked = self.world.prism_unlocked;
        self.meta.bosses_defeated = self.world.bosses_defeated;
        self.meta.gold = self.world.gold;
        self.meta.deaths = self.world.deaths;
        self.meta.run_ticks = self.world.run_ticks;
        self.meta.biomes_discovered = self.world.biomes_discovered;
        self.meta.seen_flags = self.world.seen_flags;
        let mut vis = 0u32;
        let mut taken = 0u32;
        for (i, r) in self.world.rooms.iter().enumerate() {
            if r.visited { vis |= 1u32 << i; }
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
            broken_crystals_mask: 0,
            prism_unlocked: false,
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
            slide_timer: 0,
            slide_cd: 0,
            aiming: false,
            aim_dx: 1.0,
            aim_dy: 0.0,
            analog_x: 0.0,
            analog_y: 0.0,
            aim_ticks: 0,
            bounce_combo: 0,
            max_combo: 0,
            combo_decay: 0,
            revector_left: true,
            prism: None,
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
            prev_start: false,
            prev_map: false,
            title_cursor: 0,
            show_controls: false,
            pause_cursor: 0,
            overwrite_cursor: 0,
            room_grace: 0,
        }
    }

    pub(crate) fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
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
        let max_cx = (r.w as f32 * TILE as f32 - SCREEN_W as f32).max(0.0);
        let max_cy = (r.h as f32 * TILE as f32 - SCREEN_H as f32).max(0.0);
        self.world.cam_x = (self.world.px - SCREEN_W as f32 * 0.5).clamp(0.0, max_cx);
        self.world.cam_y = (self.world.py - SCREEN_H as f32 * 0.56).clamp(0.0, max_cy);
    }

    pub(crate) fn enter_room(&mut self, room_idx: usize, sx: f32, sy: f32, trans_dir: Option<(i32, i32)>) {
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
        self.world.prism = None;
        self.world.revector_left = true;
        self.update_camera();

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        self.world.room_toast = if room.id == 0 { 0 } else { 90 };

        let boss_done = room.boss_id.map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0).unwrap_or(false);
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
                    EnemyKind::HardHat => 4,
                    EnemyKind::Gargoyle => 4,
                    EnemyKind::FlutterWisp => 3,
                    EnemyKind::HopSlime => 3,
                    EnemyKind::IronSentinel => 24,
                    _ => 20,
                };
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: if is_boss_live && sp.kind == EnemyKind::IronSentinel { -40.0 } else { sp.y },
                    vx: 0.0,
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    timer: (ei as u16 * 25) % 60,
                    is_elite: sp.is_elite,
                    shielded: false,
                    telegraph: false,
                    chill: 0,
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
        if item == ItemId::VitalChalice {
            self.world.hp = self.world.stats.max_hp;
        } else if self.world.stats.max_hp > prev_max {
            self.world.hp = (self.world.hp + (self.world.stats.max_hp - prev_max)).min(self.world.stats.max_hp);
        }
        if item == ItemId::StormCrown {
            self.meta.wins = self.meta.wins.saturating_add(1);
            self.world.mode = Mode::Won;
            self.audio.trigger(Sfx::BossWin);
        } else {
            self.audio.trigger(Sfx::ItemGet);
            self.world.banner = Some((item.name().into(), item.desc().into(), item.color(), 160));
        }
        self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 22);
        self.sync_save();
    }

    fn reset_regular_enemies_on_rest(&mut self) {
        for r in &mut self.world.rooms {
            if r.kind != RoomKind::Boss && r.kind != RoomKind::Start {
                r.cleared = false;
            }
        }
    }

    fn start_dialogue(&mut self, speaker: Speaker, pages: Vec<&str>, on_finish_boss_intro: bool) {
        self.world.dialogue = Some(Dialogue {
            speaker,
            pages: pages.into_iter().map(|s| s.to_string()).collect(),
            page_idx: 0,
            char_idx: 0,
            char_tick: 0,
            on_finish_boss_intro,
        });
    }

    pub fn step_frame(
        &mut self,
        input: InputState,
        slide_pressed: bool,
        prism_pressed: bool,
        _extra: bool,
    ) -> Vec<i16> {
        let biome = self.world.rooms[self.world.cur_room].biome;

        // Smooth fade-to-black curtain transitions
        if self.world.fade_dir != 0 {
            self.world.fade_alpha = (self.world.fade_alpha + self.world.fade_dir as i32 * 16).clamp(0, 256);
            if self.world.fade_dir > 0 && self.world.fade_alpha >= 256 {
                if self.world.pending_start_new {
                    self.world.pending_start_new = false;
                    self.meta = MetaSave::default();
                    self.meta_dirty = true;
                    self.restart(0, true);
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

        let p1 = input.p1;
        let a_now = (p1 & btn::A) != 0;
        let b_now = (p1 & btn::B) != 0;
        let up_now = (p1 & btn::UP) != 0;
        let down_now = (p1 & btn::DOWN) != 0;
        let left_now = (p1 & btn::LEFT) != 0;
        let right_now = (p1 & btn::RIGHT) != 0;
        let start_now = (p1 & btn::START) != 0;
        let map_now = (p1 & btn::SELECT) != 0;
        let slide_now = slide_pressed || b_now;
        let prism_now = prism_pressed;

        let a_edge = a_now && !self.world.prev_a;
        let slide_edge = slide_now && !self.world.prev_b;
        let prism_edge = prism_now && !self.world.prev_c;
        let up_edge = up_now && !self.world.prev_up;
        let down_edge = down_now && !self.world.prev_down;
        let start_edge = start_now && !self.world.prev_start;
        let map_edge = map_now && !self.world.prev_map;

        self.world.prev_a = a_now;
        self.world.prev_b = slide_now;
        self.world.prev_c = prism_now;
        self.world.prev_up = up_now;
        self.world.prev_down = down_now;
        self.world.prev_start = start_now;
        self.world.prev_map = map_now;

        let in_boss = self.room_boss_locked();

        // Active dialogue box with rising-inflection upward bleeps!
        if let Some(ref mut dlg) = self.world.dialogue {
            self.world.tick = self.world.tick.wrapping_add(1);
            let full_len = dlg.current_text().chars().count();
            if dlg.char_idx < full_len {
                dlg.char_tick += 1;
                if dlg.char_tick >= 2 {
                    dlg.char_tick = 0;
                    if let Some(ch) = dlg.current_text().chars().nth(dlg.char_idx) {
                        if ch == '?' {
                            self.audio.trigger_voice(true);
                        } else if ch.is_alphanumeric() && dlg.char_idx % 2 == 0 {
                            self.audio.trigger_voice(false);
                        }
                    }
                    dlg.char_idx += 1;
                }
            }
            if a_edge || start_edge || slide_edge {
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

        // Handle menus
        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.show_controls {
                    if a_edge || slide_edge || start_edge || map_edge || up_edge || down_edge {
                        self.world.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return self.audio.step_frame_stereo_floor(true, false, 1);
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.title_cursor >= item_count { self.world.title_cursor = 0; }
                if up_edge {
                    self.world.title_cursor = (self.world.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.title_cursor = (self.world.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if (a_edge || start_edge) && self.world.fade_dir == 0 {
                    let choice = if self.meta.has_save { self.world.title_cursor } else { self.world.title_cursor + 1 };
                    match choice {
                        0 => {
                            self.world.pending_continue = true;
                            self.world.fade_dir = 1;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            if self.meta.has_save {
                                self.world.mode = Mode::ConfirmOverwrite;
                                self.world.overwrite_cursor = 1; // Default safely to NO!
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
            Mode::ConfirmOverwrite => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if up_edge || down_edge {
                    self.world.overwrite_cursor ^= 1;
                    self.audio.trigger(Sfx::UiMove);
                } else if slide_edge {
                    self.world.mode = Mode::Title;
                    self.audio.trigger(Sfx::UiCancel);
                } else if a_edge || start_edge {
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
                if slide_edge {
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
                } else if a_edge || start_edge {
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
                if slide_edge || a_edge || start_edge {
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
                } else if slide_edge || start_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if a_edge || start_edge {
                    let sh = self.world.shrine_room;
                    let (sx, sy) = self.world.rooms[sh].shrine.unwrap_or((74.0, 240.0));
                    self.world.mode = Mode::Playing;
                    self.world.hp = self.world.stats.max_hp;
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
                } else if a_edge || start_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Playing => {
                if start_edge {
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
        self.world.squash *= 0.80;
        if self.world.shake > 0 { self.world.shake -= 1; }
        if let Some((_, _, _, ref mut f)) = self.world.banner {
            if *f > 1 { *f -= 1; } else { self.world.banner = None; }
        }
        if let Some((_, ref mut f)) = self.world.biome_card {
            if *f > 1 { *f -= 1; } else { self.world.biome_card = None; }
        }
        if self.world.hitstop > 0 {
            self.world.hitstop -= 1;
            self.update_particles();
            return self.audio.step_frame_stereo_floor(true, in_boss, biome);
        }

        // In-arena Boss 1 drop-in entrance! (NO arcade VS screen!)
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
                self.world.shockwaves.push((bx, 236.0, 18, 0xFFE26A));
                self.spawn_burst(bx, 238.0, 0xC8B8D4, 18);
                self.audio.trigger(Sfx::Shatter);
            }
            if self.world.boss_drop_timer == 0 && (self.world.seen_flags & (1 << 3)) == 0 {
                self.world.seen_flags |= 1 << 3;
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Whoa? Tall metal individual? Are we fighting?",
                        "Right now? Okay? Hope you like ice?",
                    ],
                    true,
                );
            }
            return self.audio.step_frame_stereo_floor(true, true, biome);
        }

        if self.world.hurt_timer > 0 { self.world.hurt_timer -= 1; }
        if self.world.slide_cd > 0 { self.world.slide_cd -= 1; }
        if self.world.on_ground {
            self.world.coyote = 5;
            self.world.revector_left = true;
            if self.world.slide_timer == 0 {
                if self.world.combo_decay > 0 {
                    self.world.combo_decay -= 1;
                } else {
                    self.world.bounce_combo = 0;
                }
            }
        } else if self.world.coyote > 0 {
            self.world.coyote -= 1;
        }
        if a_edge { self.world.jump_buf = 5; } else if self.world.jump_buf > 0 { self.world.jump_buf -= 1; }

        if left_now || right_now { self.world.seen_flags |= 1 << 4; }

        // --- PRISM / RE-VECTOR Button (C / Q / Triangle / L1) ---
        if prism_edge {
            if self.world.slide_timer > 0 && self.world.revector_left {
                // Mid-slide directional RE-VECTOR!
                self.world.revector_left = false;
                let spd = self.world.vx.hypot(self.world.vy).max(SLIDE_SPD + 0.6);
                let (dx, dy) = if up_now {
                    (0.0, -1.0)
                } else if down_now {
                    (0.0, 1.0)
                } else if left_now {
                    (-1.0, 0.0)
                } else if right_now {
                    (1.0, 0.0)
                } else {
                    (0.0, -1.0)
                };
                self.world.vx = dx * spd;
                self.world.vy = dy * spd;
                self.world.slide_timer = SLIDE_FRAMES;
                self.world.shade_glint = 14;
                self.world.squash = if dy.abs() > 0.5 { 0.45 } else { -0.35 };
                self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
                self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
                self.world.shockwaves.push((self.world.px, self.world.py - 12.0, 12, 0x7CF3FF));
                self.spawn_burst(self.world.px, self.world.py - 12.0, 0xA8F8FF, 10);
                self.audio.trigger(Sfx::ReVector);
            } else if self.world.prism_unlocked {
                // Smart 45° Ice Prism: placed 48px ahead (generous runway!), auto-angled to shoot straight UP!
                let dir = if self.world.facing_right { 1.0 } else { -1.0 };
                let slope = if self.world.facing_right { 1 } else { -1 };
                let rx = (self.world.px + dir * 48.0).clamp(32.0, self.world.rooms[self.world.cur_room].w as f32 * 16.0 - 32.0);
                let ry = (self.world.py - 14.0).clamp(32.0, self.world.rooms[self.world.cur_room].h as f32 * 16.0 - 36.0);
                self.world.prism = Some(PlacedPrism {
                    x: rx,
                    y: ry,
                    slope,
                    flash: 12,
                    cooldown: 0,
                });
                self.spawn_burst(rx, ry, 0x9DEFFF, 8);
                self.audio.trigger(Sfx::PrismPlace);
            }
        }

        // --- HOLD SLIDE TO AIM (bullet-time + bending ray!) -> RELEASE TO LAUNCH! ---
        let mut launch_now = false;
        let slide_release = !slide_now && self.world.aiming;
        let cur_aim = || Self::resolve_aim_dir(
            self.world.analog_x,
            self.world.analog_y,
            left_now,
            right_now,
            up_now,
            down_now,
            self.world.facing_right,
        );
        if slide_edge && self.world.slide_cd == 0 && !self.world.aiming {
            self.world.aiming = true;
            self.world.aim_ticks = 0;
            let (ax, ay) = cur_aim();
            self.world.aim_dx = ax;
            self.world.aim_dy = ay;
            self.world.squash = -0.25;
            self.world.shade_glint = 6;
            self.audio.trigger(Sfx::UiMove);
        }
        if self.world.aiming {
            self.world.aim_ticks = self.world.aim_ticks.saturating_add(1);
            let (ax, ay) = cur_aim();
            self.world.aim_dx = ax;
            self.world.aim_dy = ay;
            if ax > 0.1 { self.world.facing_right = true; }
            else if ax < -0.1 { self.world.facing_right = false; }
            if slide_release || self.world.aim_ticks >= 90 {
                self.world.aiming = false;
                launch_now = true;
            }
        }

        if launch_now {
            self.world.seen_flags |= 1 << 5;
            let boost = if self.world.items.contains(&ItemId::SwiftMantle) { 0.8 } else { 0.0 };
            let spd = SLIDE_SPD + boost;
            self.world.slide_timer = SLIDE_FRAMES;
            self.world.slide_cd = 10;
            self.world.vx = self.world.aim_dx * spd;
            self.world.vy = self.world.aim_dy * spd;
            // Prevent digging into floor when aiming straight horizontally on ground
            if self.world.on_ground && self.world.vy > 0.0 {
                self.world.vy = 0.0;
            }
            self.world.bounce_combo = self.world.bounce_combo.max(1);
            self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
            self.world.combo_decay = 44;
            self.world.shade_glint = 12;
            self.world.squash = -0.35;
            self.world.shockwaves.push((self.world.px, self.world.py - 12.0, 10, 0x7CF3FF));
            self.spawn_dust(self.world.px, self.world.py, -self.world.aim_dx.signum(), 5);
            self.audio.trigger(Sfx::Dash);
        }

        // --- Synchronized 0.25x bullet-time while aiming (Cube falls at SAME rate as enemies!) ---
        let slow_step = !self.world.aiming || (self.world.tick % 4) == 0;

        // --- Horizontal Movement (smooth friction + braking + jump-cancel!) ---
        if self.world.aiming {
            // Preserve horizontal/vertical drift at exact 0.25x slow-mo rate!
        } else if self.world.slide_timer > 0 {
            self.world.slide_timer -= 1;
            self.world.combo_decay = 44;
            if self.world.tick % 2 == 0 {
                let acol = if self.world.bounce_combo >= 3 { 0xFFD23F } else { 0x7CF3FF };
                self.world.afterimages.push((self.world.px, self.world.py, 9, acol));
            }
            if self.world.on_ground {
                // Smooth predictable braking if player holds opposite direction!
                let opposing = (self.world.vx > 0.5 && left_now) || (self.world.vx < -0.5 && right_now);
                if opposing {
                    self.world.vx *= 0.78;
                    if self.world.tick % 3 == 0 { self.spawn_dust(self.world.px, self.world.py, self.world.vx.signum(), 1); }
                    if self.world.vx.abs() < 2.2 { self.world.slide_timer = 0; }
                } else {
                    self.world.vx *= 0.985;
                }
            }
        } else if right_now && !left_now {
            self.world.facing_right = true;
            self.world.vx = WALK_SPD;
        } else if left_now && !right_now {
            self.world.facing_right = false;
            self.world.vx = -WALK_SPD;
        } else if self.world.on_ground {
            self.world.vx *= 0.65;
            if self.world.vx.abs() < 0.25 { self.world.vx = 0.0; }
        } else {
            self.world.vx *= 0.94;
        }

        // --- Jump (clean jump-cancel out of slide carrying horizontal momentum!) ---
        if self.world.jump_buf > 0 && self.world.coyote > 0 {
            self.world.seen_flags |= 1 << 6;
            self.world.aiming = false;
            self.world.vy = JUMP_VEL;
            self.world.on_ground = false;
            self.world.coyote = 0;
            self.world.jump_buf = 0;
            if self.world.slide_timer > 0 {
                self.world.slide_timer = 0;
                self.world.vx = self.world.vx.clamp(-5.0, 5.0);
            }
            self.world.squash = 0.35;
            self.audio.trigger(Sfx::Jump);
            self.spawn_dust(self.world.px, self.world.py, 0.0, 3);
        }
        if !a_now && self.world.vy < -2.6 && self.world.slide_timer == 0 {
            self.world.vy *= 0.80;
        }
        if !self.world.aiming && (self.world.slide_timer == 0 || self.world.vy.abs() > 0.25 || !self.world.on_ground) {
            self.world.vy = (self.world.vy + GRAVITY * if self.world.slide_timer > 0 { 0.58 } else { 1.0 }).min(MAX_FALL);
        } else if self.world.aiming && slow_step && !self.world.on_ground {
            self.world.vy = (self.world.vy + GRAVITY).min(MAX_FALL);
        }

        // --- Move + Elastic Ricochet Collisions (exact 0.25x tick cadence while aiming!) ---
        if slow_step {
            let was_ground = self.world.on_ground;
            let fall_v = self.world.vy;
            self.world.px += self.world.vx;
            self.resolve_x();
            let prev_y = self.world.py;
            self.world.py += self.world.vy;
            self.world.on_ground = false;
            self.resolve_y(prev_y, down_now);
            if !was_ground && self.world.on_ground && fall_v > 2.2 {
                self.world.squash = -0.32;
                self.spawn_dust(self.world.px, self.world.py, 0.0, 4);
                self.audio.trigger(Sfx::Land);
            }
        }

        self.update_prism_collision();
        self.update_bumpers();
        self.update_crystals();
        self.update_camera();

        if !self.room_boss_locked() && self.world.room_grace == 0 {
            self.check_doors(down_now);
        }

        // --- Interactions (UP): Save Shrine, Rune Tablets, Merchant, Pedestals ---
        if up_edge {
            self.try_interact();
        }

        if slow_step {
            self.update_enemies();
            self.update_projectiles();
        }
        self.update_pickups();
        self.update_particles();
        self.world.dmg_pops.retain_mut(|d| { d.y -= 0.45; if d.life > 1 { d.life -= 1; true } else { false } });
        self.world.afterimages.retain_mut(|a| if a.2 > 1 { a.2 -= 1; true } else { false } );
        self.world.shockwaves.retain_mut(|s| if s.2 > 1 { s.2 -= 1; true } else { false } );

        // --- Room clear / Boss 1 unlocks 45° ICE PRISM! ---
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            self.world.rooms[cur].cleared = true;
            if let Some(bid) = self.world.rooms[cur].boss_id {
                self.world.bosses_defeated |= 1u8 << bid;
                if bid == 0 && !self.world.prism_unlocked {
                    self.world.prism_unlocked = true;
                    self.world.banner = Some(("45° ICE PRISM UNLOCKED!".into(), "PRESS C/Q: PLACE MIRROR · BOUNCE UP!".into(), 0x7CF3FF, 200));
                    self.audio.trigger(Sfx::BossWin);
                    self.start_dialogue(
                        Speaker::Cube,
                        vec![
                            "Oh? They dropped a shiny diagonal mirror?",
                            "Guess I can bounce straight up now? Neat?",
                        ],
                        false,
                    );
                }
                self.sync_save();
            } else {
                self.audio.trigger(Sfx::ItemGet);
            }
        }

        self.audio.step_frame_stereo_floor(true, in_boss, biome)
    }

    fn try_interact(&mut self) {
        let cur = self.world.cur_room;
        // 1. Save Shrine
        if let Some((sx, sy)) = self.world.rooms[cur].shrine {
            if (self.world.px - sx).abs() < 28.0 && (self.world.py - sy).abs() < 34.0 {
                self.world.shrine_room = cur;
                self.world.hp = self.world.stats.max_hp;
                self.world.soul_hp = self.world.soul_hp.max(1);
                self.reset_regular_enemies_on_rest();
                self.sync_save();
                self.world.banner = Some(("CHILL RESTORED".into(), "HP FULL · GAME SAVED".into(), 0x57E37A, 100));
                self.spawn_burst(sx, sy - 16.0, 0x57E37A, 16);
                self.audio.trigger(Sfx::ItemGet);
                return;
            }
        }
        // 2. Rune Tablet
        let tab_lines = self.world.rooms[cur].tablets.iter()
            .find(|t| (self.world.px - t.x).abs() < 26.0 && (self.world.py - t.y).abs() < 32.0)
            .map(|t| (t.flag_bit, t.lines.clone()));
        if let Some((fbit, lines)) = tab_lines {
            self.world.seen_flags |= 1 << fbit;
            self.start_dialogue(Speaker::Cube, lines, false);
            self.audio.trigger(Sfx::UiConfirm);
            return;
        }
        // 3. Merchant greeting
        if let Some((mx, my)) = self.world.rooms[cur].merchant {
            if (self.world.px - mx).abs() < 26.0 && (self.world.py - my).abs() < 32.0 {
                self.world.seen_flags |= 1 << 2;
                self.start_dialogue(
                    Speaker::Cube,
                    vec![
                        "Hey, purple cloak person? Nice rug?",
                        "Do you take tiny gold squares? Cool?",
                    ],
                    false,
                );
                self.audio.trigger(Sfx::UiConfirm);
                return;
            }
        }
        // 4. Pedestals & Shop purchases
        let mut claimed = None;
        for (i, p) in self.world.rooms[cur].pedestals.iter().enumerate() {
            if !p.taken && (self.world.px - p.x).abs() < 22.0 && (self.world.py - p.y).abs() < 32.0 {
                if p.price == 0 || self.world.gold >= p.price {
                    claimed = Some((i, p.kind, p.price, p.shop_bit));
                    break;
                } else {
                    self.world.dmg_pops.push(DamagePop {
                        x: p.x, y: p.y - 36.0, text: format!("NEED {}G", p.price), color: 0xFF6B6B, life: 32,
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
            if let Some(sb) = sbit { self.world.shop_bought |= 1u8 << sb; }
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::SoulOrb => {
                    self.world.soul_hp = (self.world.soul_hp + 2).min(6);
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 12);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
                _ => {
                    self.world.hp = self.world.stats.max_hp;
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
            }
        }
    }

    fn resolve_x(&mut self) {
        let top = ((self.world.py - CUBE_H + 2.0) / 16.0).floor() as i32;
        let bot = ((self.world.py - 2.0) / 16.0).floor() as i32;
        if self.world.vx > 0.0 {
            let right = ((self.world.px + HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(right, ty) == RoomTile::Solid {
                    self.world.px = right as f32 * 16.0 - HALF_W;
                    if self.world.slide_timer > 0 && self.world.wall_hit_cd == 0 {
                        self.ricochet_x(-1.0);
                    } else {
                        self.world.vx = 0.0;
                    }
                    break;
                }
            }
        } else if self.world.vx < 0.0 {
            let left = ((self.world.px - HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(left, ty) == RoomTile::Solid {
                    self.world.px = (left + 1) as f32 * 16.0 + HALF_W;
                    if self.world.slide_timer > 0 && self.world.wall_hit_cd == 0 {
                        self.ricochet_x(1.0);
                    } else {
                        self.world.vx = 0.0;
                    }
                    break;
                }
            }
        }
    }

    fn ricochet_x(&mut self, dir: f32) {
        self.world.wall_hit_cd = 6;
        // Predictable 88% damped wall rebound — no infinite chaotic ping-pong!
        let spd = (self.world.vx.abs() * 0.88).max(3.6);
        self.world.vx = dir * spd;
        self.world.facing_right = dir > 0.0;
        self.world.slide_timer = (self.world.slide_timer + 6).min(SLIDE_FRAMES);
        self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
        self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
        self.world.combo_decay = 48;
        self.world.shade_glint = 12;
        self.world.squash = -0.38;
        self.world.hitstop = 2;
        self.world.shake = 3;
        self.audio.trigger_bounce(self.world.bounce_combo);
        self.spawn_burst(self.world.px - dir * HALF_W, self.world.py - 12.0, 0x9DEFFF, 8);
        self.world.dmg_pops.push(DamagePop {
            x: self.world.px, y: self.world.py - 28.0, text: format!("{}x", self.world.bounce_combo), color: 0xFFF2A6, life: 24,
        });
    }

    /// True 360° analog stick aim when deflected past deadzone; crisp 8-way D-Pad/keyboard fallback!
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
        let mut dx: f32 = if right && !left { 1.0 } else if left && !right { -1.0 } else { 0.0 };
        let dy: f32 = if up && !down { -1.0 } else if down && !up { 1.0 } else { 0.0 };
        if dx == 0.0 && dy == 0.0 {
            dx = if facing_right { 1.0 } else { -1.0 };
        }
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        (dx / len, dy / len)
    }

    /// Exact 1-frame trajectory simulator matching `step_frame`, `resolve_x`, `resolve_y`,
    /// `update_prism_collision`, and `update_bumpers` pixel-for-pixel!
    pub fn simulate_aim_preview(&self) -> (Vec<(f32, f32, bool)>, Option<(f32, f32)>) {
        let mut pts = Vec::with_capacity(28);
        let mut bounce_pt = None;
        let boost = if self.world.items.contains(&ItemId::SwiftMantle) { 0.8 } else { 0.0 };
        let spd = SLIDE_SPD + boost;
        let mut px = self.world.px;
        let mut py = self.world.py;
        let mut vx = self.world.aim_dx * spd;
        let mut vy = self.world.aim_dy * spd;
        let mut on_ground = self.world.on_ground;
        if on_ground && vy > 0.0 { vy = 0.0; }
        let mut bounced = false;
        let cur = self.world.cur_room;
        let bumpers = &self.world.rooms[cur].bumpers;

        for frame in 1..=36u8 {
            // Exact same friction & gravity as real slide!
            if on_ground { vx *= 0.985; }
            if vy.abs() > 0.25 || !on_ground {
                vy = (vy + GRAVITY * 0.58).min(MAX_FALL);
            }

            // Horizontal move + exact wall box check (`resolve_x` parity)
            px += vx;
            let top_r = ((py - CUBE_H + 2.0) / 16.0).floor() as i32;
            let bot_r = ((py - 2.0) / 16.0).floor() as i32;
            if vx > 0.0 {
                let right = ((px + HALF_W) / 16.0).floor() as i32;
                if (top_r..=bot_r).any(|ty| self.tile_at(right, ty) == RoomTile::Solid) {
                    px = right as f32 * 16.0 - HALF_W;
                    if !bounced {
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
                    if !bounced {
                        vx = (vx.abs() * 0.88).max(3.6);
                        bounced = true;
                        bounce_pt = Some((px - HALF_W, py - 12.0));
                    } else {
                        break;
                    }
                }
            }

            // Vertical move + exact floor/platform/ceiling check (`resolve_y` parity)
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
                    if vy < -3.5 {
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

            // 45° Ice Prism reflection (exact `update_prism_collision` parity!)
            let cy = py - 12.0;
            if !bounced {
                if let Some(ref pr) = self.world.prism {
                    if (px - pr.x).abs() < 24.0 && (cy - pr.y).abs() < 24.0 {
                        let (mut nvx, mut nvy) = if pr.slope >= 0 { (-vy, -vx) } else { (vy, vx) };
                        if nvx.hypot(nvy) < 7.2 {
                            let s = nvx.hypot(nvy).max(0.01);
                            nvx = (nvx / s) * 7.6;
                            nvy = (nvy / s) * 7.6;
                        }
                        if nvy < 0.0 && nvx.abs() < 0.8 { nvy = nvy.min(-8.2); }
                        vx = nvx;
                        vy = nvy;
                        bounced = true;
                        bounce_pt = Some((pr.x, pr.y));
                        pts.push((pr.x, pr.y, true));
                        continue;
                    }
                }
            }

            // Crystal Bumper 8-way snapped bounce (exact `update_bumpers` parity!)
            if !bounced {
                if let Some(b) = bumpers.iter().find(|b| (px - b.x).hypot(cy - b.y) < b.r + 11.0) {
                    let ang = (cy - b.y).atan2(px - b.x);
                    let snap = (ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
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
                let hit_plat = t == RoomTile::Platform && !drop_through && prev_y <= bot as f32 * 16.0 + 4.0;
                if t == RoomTile::Solid || hit_plat {
                    self.world.py = bot as f32 * 16.0;
                    if self.world.slide_timer > 0 && self.world.vy > 4.2 {
                        self.world.vy = -self.world.vy * 0.85;
                        self.world.squash = -0.35;
                        self.audio.trigger_bounce(self.world.bounce_combo);
                    } else {
                        self.world.vy = 0.0;
                        self.world.on_ground = true;
                    }
                    break;
                } else if t == RoomTile::Spike {
                    if self.world.slide_timer > 0 {
                        self.world.py = bot as f32 * 16.0;
                        self.world.vy = -6.2;
                        self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
                        self.audio.trigger_bounce(self.world.bounce_combo);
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
                    if self.world.slide_timer > 0 && self.world.vy < -3.5 {
                        self.world.vy = -self.world.vy * 0.85;
                        self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
                        self.audio.trigger_bounce(self.world.bounce_combo);
                    } else {
                        self.world.vy = 0.0;
                    }
                    break;
                }
            }
        }
    }

    fn update_prism_collision(&mut self) {
        let mut hit = None;
        let cy = self.world.py - 12.0;
        let sliding = self.world.slide_timer > 0;
        if let Some(ref mut pr) = self.world.prism {
            if pr.flash > 0 { pr.flash -= 1; }
            if pr.cooldown > 0 {
                pr.cooldown -= 1;
            } else if sliding && (self.world.px - pr.x).abs() < 24.0 && (cy - pr.y).abs() < 24.0 {
                pr.flash = 16;
                pr.cooldown = 10;
                hit = Some((pr.x, pr.y, pr.slope));
            }
        }
        if let Some((px, py, slope)) = hit {
            let (ovx, ovy) = (self.world.vx, self.world.vy);
            // 45° mirror reflection: '/' swaps (vx,vy) -> (-vy,-vx); '\' swaps -> (vy,vx)!
            let (mut nvx, mut nvy) = if slope >= 0 { (-ovy, -ovx) } else { (ovy, ovx) };
            if nvx.hypot(nvy) < 7.2 {
                let s = nvx.hypot(nvy).max(0.01);
                nvx = (nvx / s) * 7.6;
                nvy = (nvy / s) * 7.6;
            }
            if nvy < 0.0 && nvx.abs() < 0.8 { nvy = nvy.min(-8.2); }
            self.world.vx = nvx;
            self.world.vy = nvy;
            self.world.facing_right = nvx >= 0.0;
            self.world.slide_timer = SLIDE_FRAMES + 4;
            self.world.revector_left = true;
            self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
            self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
            self.world.combo_decay = 52;
            self.world.shade_glint = 14;
            self.world.hitstop = 3;
            self.world.shake = 4;
            self.world.shockwaves.push((px, py, 14, 0x9DEFFF));
            self.spawn_burst(px, py, 0xFFFFFF, 10);
            self.audio.trigger(Sfx::ReVector);
        }
    }

    fn update_bumpers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.py - 12.0;
        let mut hit = None;
        for (i, b) in self.world.rooms[cur].bumpers.iter_mut().enumerate() {
            if b.hit_flash > 0 { b.hit_flash -= 1; }
            let dx = self.world.px - b.x;
            let dy = cy - b.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < b.r + 11.0 && b.hit_flash == 0 {
                b.hit_flash = 12;
                let nx = if d > 0.1 { dx / d } else { 0.0 };
                let ny = if d > 0.1 { dy / d } else { -1.0 };
                hit = Some((i, b.x, b.y, nx, ny));
            }
        }
        if let Some((_, bx, by, nx, ny)) = hit {
            // Predictable 8-way snapped pinball angle (never weird random 2-px deflections!)
            let raw_ang = ny.atan2(nx);
            let snap_ang = (raw_ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
            let launch = 6.8;
            self.world.vx = snap_ang.cos() * launch;
            self.world.vy = snap_ang.sin() * launch;
            self.world.slide_timer = SLIDE_FRAMES;
            self.world.revector_left = true;
            self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
            self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
            self.world.combo_decay = 52;
            self.world.shade_glint = 12;
            self.world.hitstop = 3;
            self.world.shake = 4;
            self.world.shockwaves.push((bx, by, 14, 0x7CF3FF));
            self.spawn_burst(bx, by, 0x9DEFFF, 10);
            self.audio.trigger_bounce(self.world.bounce_combo);
            self.world.dmg_pops.push(DamagePop {
                x: bx, y: by - 16.0, text: format!("{}x!", self.world.bounce_combo), color: 0xFFD23F, life: 26,
            });
        }
    }

    fn update_crystals(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.py - 12.0;
        let mut shattered = Vec::new();
        let mut bumped = Vec::new();
        for c in &mut self.world.rooms[cur].crystals {
            if c.broken { continue; }
            if c.shake > 0 { c.shake -= 1; }
            let left = c.x - c.w * 0.5;
            let right = c.x + c.w * 0.5;
            let top = c.y - c.h;
            let overlap_x = self.world.px + HALF_W > left && self.world.px - HALF_W < right;
            let overlap_y = self.world.py > top && cy - 10.0 < c.y;
            if overlap_x && overlap_y {
                let combo = self.world.bounce_combo;
                if self.world.slide_timer > 0 && combo >= c.req_combo {
                    c.broken = true;
                    shattered.push((c.id, c.x, c.y - c.h * 0.5));
                } else {
                    c.shake = 10;
                    let push = if self.world.px < c.x { -1.0 } else { 1.0 };
                    self.world.px = if push < 0.0 { left - HALF_W - 1.0 } else { right + HALF_W + 1.0 };
                    if self.world.slide_timer > 0 {
                        bumped.push((c.x, c.y - c.h * 0.5, push, c.req_combo));
                    } else {
                        self.world.vx = 0.0;
                    }
                }
            }
        }
        for (cid, cx, cy) in shattered {
            self.world.broken_crystals_mask |= 1u32 << cid;
            self.world.hitstop = 5;
            self.world.shake = 6;
            self.world.shockwaves.push((cx, cy, 16, 0xA8F8FF));
            self.spawn_burst(cx, cy, 0x7CF3FF, 18);
            self.audio.trigger(Sfx::Shatter);
            self.sync_save();
        }
        for (cx, cy, push, req) in bumped {
            self.ricochet_x(push);
            self.world.dmg_pops.push(DamagePop {
                x: cx, y: cy - 22.0, text: format!("NEED {}x!", req), color: 0xFF9E9E, life: 36,
            });
        }
    }

    fn check_doors(&mut self, down_now: bool) {
        let r = &self.world.rooms[self.world.cur_room];
        let (gx, gy, rw, rh) = (r.gx, r.gy, r.w as f32 * 16.0, r.h as f32 * 16.0);
        let floor_y = rh - 32.0;
        let in_l = self.world.py >= r.door_l_row as f32 * 16.0 && self.world.py <= (r.door_l_row + 5) as f32 * 16.0;
        let in_r = self.world.py >= r.door_r_row as f32 * 16.0 && self.world.py <= (r.door_r_row + 5) as f32 * 16.0;
        let in_u = self.world.px >= r.door_u_col as f32 * 16.0 - 12.0 && self.world.px <= (r.door_u_col + 4) as f32 * 16.0 + 12.0;
        let in_d = self.world.px >= r.door_d_col as f32 * 16.0 - 8.0 && self.world.px <= (r.door_d_col + 4) as f32 * 16.0 + 8.0;

        let dir = if self.world.px <= HALF_W + 2.0 && r.door_l && in_l {
            Some((gx - 1, gy, (-1, 0)))
        } else if self.world.px >= rw - HALF_W - 2.0 && r.door_r && in_r {
            Some((gx + 1, gy, (1, 0)))
        } else if self.world.py <= CUBE_H + 6.0 && r.door_u && in_u {
            Some((gx, gy - 1, (0, -1)))
        } else if r.door_d && in_d && (self.world.py > floor_y + 4.0 || (down_now && self.world.py >= floor_y - 2.0)) {
            Some((gx, gy + 1, (0, 1)))
        } else {
            None
        };
        if let Some((nx, ny, tdir)) = dir {
            if let Some(idx) = self.world.rooms.iter().position(|rr| rr.gx == nx && rr.gy == ny) {
                let d = &self.world.rooms[idx];
                let (sx, sy) = match tdir {
                    (-1, 0) => ((d.w as f32 * 16.0) - 32.0, (d.door_r_row + 4) as f32 * 16.0),
                    (1, 0) => (32.0, (d.door_l_row + 4) as f32 * 16.0),
                    (0, -1) => ((d.door_d_col + 2) as f32 * 16.0, (d.h - 2) as f32 * 16.0 - 12.0),
                    _ => ((d.door_u_col + 2) as f32 * 16.0, 46.0),
                };
                self.enter_room(idx, sx, sy, Some(tdir));
            }
        }
    }

    fn update_enemies(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (r.w as i32, r.h as i32);
        let room_w = (rw * TILE) as f32;
        let floor_y = (rh - 2) as f32 * 16.0;
        let px = self.world.px;
        let py = self.world.py;
        let sliding = self.world.slide_timer > 0;
        let combo = self.world.bounce_combo.max(1);

        let mut shots = Vec::new();
        let mut hit_idx = None;
        let mut hurt_player = false;
        let mut bounced_dir = 0.0f32;

        for (ei, e) in self.world.enemies.iter_mut().enumerate() {
            if !e.alive { continue; }
            if e.hurt_flash > 0 { e.hurt_flash -= 1; }
            if e.stagger > 0 { e.stagger -= 1; continue; }
            e.timer = e.timer.wrapping_add(1);
            e.telegraph = false;

            match e.kind {
                EnemyKind::HopSlime => {
                    if e.y < floor_y || e.vy < 0.0 {
                        e.vy = (e.vy + 0.25).min(5.5);
                        e.y += e.vy;
                        e.x = (e.x + e.vx).clamp(28.0, room_w - 28.0);
                        if e.y >= floor_y { e.y = floor_y; e.vy = 0.0; e.vx = 0.0; }
                    } else {
                        let w = e.timer % 76;
                        e.telegraph = (46..74).contains(&w);
                        if w == 74 {
                            e.vx = if px < e.x { -1.3 } else { 1.3 };
                            e.vy = -4.2;
                        }
                    }
                }
                EnemyKind::HardHat => {
                    let cyc = e.timer % 140;
                    e.shielded = cyc < 44;
                    e.telegraph = (62..88).contains(&cyc);
                    if !e.shielded && cyc == 88 {
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        shots.push(Projectile {
                            x: e.x + dir * 10.0, y: e.y - 9.0, vx: dir * 2.1, vy: 0.0,
                            damage: 1, size: 6, color: 0xFF9F43, friendly: false, life: 160,
                        });
                    }
                }
                EnemyKind::Gargoyle => {
                    e.telegraph = (72..106).contains(&e.timer);
                    if e.timer >= 106 {
                        e.timer = 0;
                        let dx = px - e.x;
                        let dy = (py - 12.0) - (e.y - 12.0);
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        shots.push(Projectile {
                            x: e.x, y: e.y - 12.0, vx: (dx / len) * 2.3, vy: (dy / len) * 2.3,
                            damage: 1, size: 6, color: 0xFF9F43, friendly: false, life: 170,
                        });
                    }
                }
                EnemyKind::FlutterWisp => {
                    let dx = px - e.x;
                    let dy = (py - 16.0) - e.y;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    e.x = (e.x + (dx / len) * 0.55).clamp(28.0, room_w - 28.0);
                    e.y = (e.y + (dy / len) * 0.4).clamp(40.0, floor_y - 16.0);
                }
                EnemyKind::IronSentinel => {
                    let enrage = e.hp <= e.max_hp / 2;
                    let period = if enrage { 116 } else { 140 };
                    let cyc = e.timer % period;
                    let jump_at = if enrage { 42 } else { 48 };
                    let fire_at = if enrage { 92 } else { 108 };
                    e.telegraph = (jump_at - 30..jump_at).contains(&cyc) || (fire_at - 30..fire_at).contains(&cyc);
                    if e.y < floor_y || e.vy < 0.0 {
                        e.vy = (e.vy + 0.28).min(6.0);
                        e.y += e.vy;
                        if e.y >= floor_y { e.y = floor_y; e.vy = 0.0; e.vx *= 0.2; }
                    } else {
                        e.vx *= 0.85;
                    }
                    e.x = (e.x + e.vx).clamp(42.0, room_w - 42.0);
                    if cyc == jump_at {
                        e.vy = -5.6;
                        e.vx = (if px < e.x { -1.0 } else { 1.0 }) * if enrage { 2.2 } else { 1.8 };
                    } else if cyc == fire_at {
                        let ang = ((py - 12.0) - (e.y - 24.0)).atan2(px - e.x);
                        let spread: &[f32] = if enrage { &[-0.32, 0.0, 0.32] } else { &[-0.24, 0.24] };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x, y: e.y - 24.0, vx: (ang + off).cos() * 2.2, vy: (ang + off).sin() * 2.2,
                                damage: 1, size: 7, color: 0xFF7B29, friendly: false, life: 190,
                            });
                        }
                    }
                }
                _ => {}
            }

            let (ehw, eh) = match e.kind {
                EnemyKind::IronSentinel => (20.0, 42.0),
                _ => (11.0, 18.0),
            };
            let ey_mid = if e.kind == EnemyKind::FlutterWisp { e.y } else { e.y - eh * 0.5 };
            if (px - e.x).abs() < HALF_W + ehw && ((py - 12.0) - ey_mid).abs() < 12.0 + eh * 0.5 {
                if sliding {
                    if self.world.enemy_hit_cd == 0 {
                        hit_idx = Some((ei, e.x, ey_mid, combo));
                        bounced_dir = if px < e.x { -1.0 } else { 1.0 };
                    }
                } else {
                    hurt_player = true;
                }
            }
        }
        self.world.projectiles.extend(shots);

        if let Some((ei, ex, ey, dmg)) = hit_idx {
            self.world.enemy_hit_cd = 7;
            self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
            self.world.max_combo = self.world.max_combo.max(self.world.bounce_combo);
            self.world.combo_decay = 52;
            self.world.vx = bounced_dir * (SLIDE_SPD + 0.4);
            self.world.vy = -3.8;
            self.world.slide_timer = SLIDE_FRAMES;
            self.world.revector_left = true;
            self.world.shade_glint = 14;
            self.world.hitstop = 4;
            self.world.shake = 5;
            self.damage_enemy(ei, dmg as i32, ex, ey);
        } else if hurt_player {
            self.hurt_player_dmg(1);
        }
    }

    fn damage_enemy(&mut self, ei: usize, dmg: i32, ex: f32, ey: f32) {
        let mut killed = false;
        let mut is_boss = false;
        if let Some(e) = self.world.enemies.get_mut(ei) {
            if !e.alive { return; }
            is_boss = e.kind == EnemyKind::IronSentinel;
            let eff = if e.shielded && dmg < 2 { 0 } else { dmg };
            e.hp -= eff;
            e.hurt_flash = 6;
            if is_boss && dmg >= 2 { e.stagger = 22; }
            if eff == 0 {
                self.audio.trigger(Sfx::Deflect);
                self.world.dmg_pops.push(DamagePop { x: ex, y: ey - 16.0, text: "2x!".into(), color: 0xFFE26A, life: 28 });
                return;
            }
            if e.hp <= 0 {
                e.alive = false;
                killed = true;
            }
        }
        self.world.dmg_pops.push(DamagePop {
            x: ex, y: ey - 18.0, text: format!("{dmg}"), color: if dmg >= 2 { 0xFFD23F } else { 0x9DEFFF }, life: 26,
        });
        if killed {
            self.world.shake = if is_boss { 10 } else { 4 };
            self.world.hitstop = if is_boss { 7 } else { 3 };
            self.world.shockwaves.push((ex, ey, if is_boss { 20 } else { 12 }, if is_boss { 0xFFF2A6 } else { 0x7CF3FF }));
            self.spawn_burst(ex, ey, 0x7CF3FF, if is_boss { 28 } else { 12 });
            self.audio.trigger(Sfx::Kill);
            if !is_boss {
                for k in 0..3 {
                    self.world.pickups.push(Pickup {
                        kind: PickupKind::Coin, x: ex, y: ey, vx: (k as f32 - 1.0) * 1.1, vy: -2.6, life: 540,
                    });
                }
            }
        } else {
            self.spawn_burst(ex, ey, 0xFFFFFF, 7);
            self.audio.trigger_bounce(self.world.bounce_combo);
        }
    }

    fn update_projectiles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.projectiles.len());
        let mut hurt = false;
        let mut hits = Vec::new();
        let px = self.world.px;
        let py = self.world.py - 12.0;
        let sliding = self.world.slide_timer > 0;
        for mut pr in std::mem::take(&mut self.world.projectiles) {
            if pr.life == 0 { continue; }
            pr.life -= 1;
            pr.x += pr.vx;
            pr.y += pr.vy;
            if self.tile_at((pr.x / 16.0).floor() as i32, (pr.y / 16.0).floor() as i32) == RoomTile::Solid {
                continue;
            }
            if pr.friendly {
                let mut hit = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive { continue; }
                    if (pr.x - e.x).abs() < 18.0 && (pr.y - (e.y - 16.0)).abs() < 22.0 {
                        hits.push((ei, pr.damage, e.x, e.y - 16.0));
                        hit = true;
                        break;
                    }
                }
                if !hit { keep.push(pr); }
            } else if (pr.x - px).abs() < HALF_W + 4.0 && (pr.y - py).abs() < 14.0 {
                if sliding {
                    // Parry/reflect enemy projectile cleanly on slide contact!
                    pr.friendly = true;
                    pr.vx = -pr.vx * 1.65;
                    pr.vy = -pr.vy * 1.65;
                    pr.damage = 2;
                    pr.color = 0x7CF3FF;
                    self.world.bounce_combo = (self.world.bounce_combo + 1).min(9);
                    self.world.shade_glint = 12;
                    self.audio.trigger_bounce(self.world.bounce_combo);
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
        if hurt { self.hurt_player_dmg(1); }
    }

    fn update_pickups(&mut self) {
        let px = self.world.px;
        let py = self.world.py - 12.0;
        let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
        let mut gold = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in std::mem::take(&mut self.world.pickups) {
            if pk.life == 0 { continue; }
            pk.life -= 1;
            let dx = px - pk.x;
            let dy = py - pk.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < 58.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.45;
                pk.vy += (dy / d) * 0.45;
            } else {
                pk.vy = (pk.vy + 0.25).min(5.0);
                pk.vx *= 0.94;
            }
            pk.x += pk.vx;
            pk.y += pk.vy;
            if pk.y >= floor_y { pk.y = floor_y; pk.vy = 0.0; }
            if (pk.x - px).abs() < 14.0 && (pk.y - py).abs() < 18.0 {
                gold += 1;
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        if gold > 0 { self.world.gold += gold; self.audio.trigger(Sfx::Pickup); }
    }

    fn hurt_player_dmg(&mut self, dmg: i32) {
        if self.world.hurt_timer > 0 || self.world.mode != Mode::Playing { return; }
        self.world.hurt_timer = 48;
        self.world.vy = -3.8;
        self.world.bounce_combo = 0;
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
            let spread = if dir == 0.0 { if i % 2 == 0 { -1.0 } else { 1.0 } } else { dir };
            self.world.particles.push(Particle {
                x: x + spread * 3.0, y: y - 1.5,
                vx: spread * (0.55 + i as f32 * 0.25), vy: -0.6 - (i as f32 % 3.0) * 0.25,
                color: if i % 2 == 0 { 0xB8F0FF } else { 0x62B8D4 }, life: 10 + i as u16 * 2, size: 3,
            });
        }
    }

    fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.55;
            self.world.particles.push(Particle {
                x, y, vx: ang.cos() * spd, vy: ang.sin() * spd - 0.8,
                color, life: 14 + (i as u16 % 12), size: if i % 3 == 0 { 3 } else { 2 },
            });
        }
    }

    fn update_particles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.particles.len());
        for mut pt in std::mem::take(&mut self.world.particles) {
            pt.x += pt.vx; pt.y += pt.vy; pt.vy += 0.14;
            if pt.life > 1 { pt.life -= 1; keep.push(pt); }
        }
        self.world.particles = keep;
    }
}
