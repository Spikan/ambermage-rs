//! Amber Mage Metroidvania simulation core (lean, zero-rewind, zero dead code).
//! Features Mega Man ranged casting + Hollow Knight-style aimed Staff Slash / Pogo,
//! Soul-recharged Solar Nova, Hollow Knight-style Merchant stalls, bench-style enemy
//! respawns, unified grounded enemy physics, and persistent `mv2` saves.

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{SCREEN_H, SCREEN_W};
use crate::items::{ItemId, Stats};
use crate::rooms::{EnemyKind, PedestalKind, RoomKind, RoomTile, TILE};
use crate::save::MetaSave;
use crate::traits::{btn, InputState};
use crate::types::{
    DamagePop, Enemy, LightningArc, Mode, Particle, Pickup, PickupKind, Projectile, SlashArc,
    SlashDir, Transition, WorldState,
};
use crate::world::{build_world, DoorSide, GateKind};

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 6.8;
const JUMP_VEL: f32 = -6.9;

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
        g.enter_room(0, 210.0, 240.0, None);
        g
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
        self.enter_room(0, 210.0, 240.0, None);
        if start_playing {
            self.world.biomes_discovered = 1;
            self.world.biome_card = Some((1, 180));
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
        w.seals = self.meta.seals;
        w.bosses_defeated = self.meta.bosses_defeated;
        w.gold = self.meta.gold;
        w.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.biomes_discovered = self.meta.biomes_discovered;
        w.items = self.meta.items_vec();
        w.stats = Stats::from_items(&w.items);
        w.hp = w.stats.max_hp;
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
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
        let (sx, sy) = w.rooms[spawn_room].shrine.unwrap_or((210.0, 240.0));
        self.world = w;
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(spawn_room, sx, sy, None);
        self.world.banner = Some((
            "PROGRESS RESTORED".into(),
            format!("SEALS {}/3  ·  RELICS {}", self.world.seals_count(), self.world.items.len()),
            0x7CF3FF,
            120,
        ));
    }

    pub(crate) fn sync_save(&mut self) {
        self.meta.has_save = true;
        self.meta.shrine_room = self.world.shrine_room as u32;
        self.meta.shop_bought = self.world.shop_bought;
        self.meta.gates_open = self.world.gates_open;
        self.meta.seals = self.world.seals;
        self.meta.bosses_defeated = self.world.bosses_defeated;
        self.meta.gold = self.world.gold;
        self.meta.deaths = self.world.deaths;
        self.meta.run_ticks = self.world.run_ticks;
        self.meta.biomes_discovered = self.world.biomes_discovered;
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
            gates_open: 0,
            seals: 0,
            bosses_defeated: 0,
            px: 210.0,
            py: 240.0,
            cam_x: 0.0,
            cam_y: 0.0,
            vx: 0.0,
            vy: 0.0,
            facing_right: true,
            on_ground: true,
            coyote: 0,
            jump_buf: 0,
            air_jumps_left: 0,
            dash_timer: 0,
            dash_cd: 0,
            fire_cd: 0,
            slash_cd: 0,
            slash: None,
            cast_anim: 0,
            charge_ticks: 0,
            hurt_timer: 0,
            hp: stats.max_hp,
            soul_hp: 0,
            spell_charges: 1,
            nova_soul: 0,
            gold: 0,
            deaths: 0,
            items: Vec::new(),
            stats,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            dmg_pops: Vec::new(),
            arcs: Vec::new(),
            afterimages: Vec::new(),
            shockwaves: Vec::new(),
            muzzle_flash: 0,
            banner: None,
            biome_card: None,
            biomes_discovered: 0,
            room_toast: 0,
            boss_intro: 0,
            boss_dps_bucket: 0.0,
            chrono_slow: 0,
            hitstop: 0,
            shake: 0,
            prev_a: false,
            prev_b: false,
            prev_up: false,
            prev_down: false,
            prev_dash: false,
            prev_spell: false,
            prev_slash: false,
            prev_start: false,
            prev_map: false,
            title_cursor: 0,
            show_controls: false,
            pause_cursor: 0,
            room_grace: 0,
        }
    }

    pub(crate) fn is_gate_unlocked(&self, kind: GateKind, flag_id: u8) -> bool {
        if kind == GateKind::ThreeSeals {
            return (self.world.seals & 0b111) == 0b111;
        }
        (self.world.gates_open & (1u8 << flag_id)) != 0
    }

    pub(crate) fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
    }

    pub(crate) fn side_locked_gate(&self, side: DoorSide) -> Option<(GateKind, u8)> {
        let room = &self.world.rooms[self.world.cur_room];
        for g in &room.gates {
            if g.side == side && !self.is_gate_unlocked(g.kind, g.flag_id) {
                return Some((g.kind, g.flag_id));
            }
        }
        None
    }

    fn snap_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = ((r.w as i32 * TILE) - SCREEN_W as i32).max(0) as f32;
        let max_cy = ((r.h as i32 * TILE) - SCREEN_H as i32).max(0) as f32;
        self.world.cam_x = (self.world.px - SCREEN_W as f32 * 0.5).clamp(0.0, max_cx);
        self.world.cam_y = (self.world.py - SCREEN_H as f32 * 0.55).clamp(0.0, max_cy);
    }

    fn update_camera(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let max_cx = ((r.w as i32 * TILE) - SCREEN_W as i32).max(0) as f32;
        let max_cy = ((r.h as i32 * TILE) - SCREEN_H as i32).max(0) as f32;
        let tx = (self.world.px - SCREEN_W as f32 * 0.5).clamp(0.0, max_cx);
        let ty = (self.world.py - SCREEN_H as f32 * 0.55).clamp(0.0, max_cy);
        self.world.cam_x += (tx - self.world.cam_x) * 0.16;
        self.world.cam_y += (ty - self.world.cam_y) * 0.16;
    }

    /// Bench-style respawn: regular rooms only refill when resting at a Save Shrine or dying!
    fn reset_regular_enemies_on_rest(&mut self) {
        for r in &mut self.world.rooms {
            if r.kind != RoomKind::Boss && !r.spawns.is_empty() {
                r.cleared = false;
            }
        }
    }

    fn enter_room(&mut self, room_idx: usize, spawn_x: f32, spawn_y: f32, trans_dir: Option<(i32, i32)>) {
        if let Some((dx, dy)) = trans_dir {
            self.render_room_into_prev();
            self.transition = Some(Transition { dx, dy, frame: 0 });
        }
        self.world.cur_room = room_idx;
        self.world.px = spawn_x;
        self.world.py = spawn_y;
        self.snap_camera();
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.afterimages.clear();
        self.world.shockwaves.clear();
        self.world.enemies.clear();
        self.world.dmg_pops.clear();
        self.world.arcs.clear();
        self.world.slash = None;
        self.world.room_grace = 14;
        self.world.room_toast = 110;
        self.world.boss_dps_bucket = 0.0;

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        let cur_biome = room.biome;
        let b_bit = 1u8 << ((cur_biome.saturating_sub(1)) % 5);
        let newly_discovered =
            self.world.mode == Mode::Playing && (self.world.biomes_discovered & b_bit) == 0;
        if newly_discovered {
            self.world.biomes_discovered |= b_bit;
            self.world.biome_card = Some((cur_biome, 180));
            self.world.room_toast = 0;
            self.audio.trigger(Sfx::ItemGet);
        }

        let is_boss_room = room.kind == RoomKind::Boss;
        let boss_done = room
            .boss_id
            .map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0)
            .unwrap_or(false);
        if is_boss_room && !boss_done {
            room.cleared = false;
            self.world.boss_intro = 68;
        }

        let biome_scale: f32 = match cur_biome {
            1 => 1.0,
            2 => 1.55,
            3 => 2.15,
            4 => 2.80,
            _ => 3.60,
        };
        if !room.cleared {
            for (ei, sp) in room.spawns.iter().enumerate() {
                let (base_hp, is_boss) = match sp.kind {
                    EnemyKind::HardHat => (6.0, false),
                    EnemyKind::Gargoyle => (6.0, false),
                    EnemyKind::FlutterWisp => (5.0, false),
                    EnemyKind::HopSlime => (5.0, false),
                    EnemyKind::IronSentinel => (44.0, true),
                    EnemyKind::PyroArchon => (78.0, true),
                    EnemyKind::SolarSovereign => (128.0, true),
                };
                let elite_mult = if sp.is_elite { 1.65 } else { 1.0 };
                let hp = (base_hp * if is_boss { biome_scale * 0.85 } else { biome_scale } * elite_mult)
                    .round()
                    .max(4.0) as i32;
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: sp.y,
                    vx: if matches!(sp.kind, EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { 0.7 } else { 0.0 },
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    timer: (ei as u16 * 30) % 75,
                    is_elite: sp.is_elite,
                    shielded: false,
                    telegraph: false,
                    chill: 0,
                    hurt_flash: 0,
                });
            }
        }
        if newly_discovered {
            self.sync_save();
        }
    }

    pub fn grant_item(&mut self, item: ItemId) {
        self.world.items.push(item);
        let prev_max = self.world.stats.max_hp;
        self.world.stats = Stats::from_items(&self.world.items);
        if item == ItemId::VitalChalice {
            self.world.hp = self.world.stats.max_hp;
        } else if item == ItemId::IronBuckler {
            self.world.soul_hp = (self.world.soul_hp + 2).min(6);
        } else if self.world.stats.max_hp > prev_max {
            self.world.hp = (self.world.hp + (self.world.stats.max_hp - prev_max))
                .min(self.world.stats.max_hp);
        }
        let hint = match item {
            ItemId::WindBoots => "DOUBLE JUMP UNLOCKED!",
            ItemId::FrostPrism => "SHATTERS BLUE FROST GATES",
            ItemId::ChainSpark => "POWERS GOLD SPARK GATES",
            ItemId::SunfireCore => "HOLD CAST: SHATTERS SOLAR GATES",
            _ => item.desc(),
        };
        self.world.banner = Some((item.name().into(), hint.into(), item.color(), 170));
        self.audio.trigger(Sfx::BossWin);
        self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 20);
        self.sync_save();
    }

    fn gain_nova_soul(&mut self, amt: u8) {
        if self.world.spell_charges >= 3 {
            self.world.nova_soul = 0;
            return;
        }
        self.world.nova_soul = self.world.nova_soul.saturating_add(amt);
        if self.world.nova_soul >= 10 {
            self.world.nova_soul -= 10;
            self.world.spell_charges = (self.world.spell_charges + 1).min(3);
            self.world.dmg_pops.push(DamagePop {
                x: self.world.px,
                y: self.world.py - 30.0,
                text: "+NOVA".into(),
                color: 0xFFF2A6,
                life: 36,
            });
            self.audio.trigger(Sfx::Pickup);
        }
    }

    fn cast_active_spell(&mut self) {
        if self.world.spell_charges == 0 { return; }
        self.world.spell_charges -= 1;
        self.world.chrono_slow = self.world.chrono_slow.max(90);
        self.world.shake = 8;
        self.world.hitstop = 3;

        let px = self.world.px;
        let py = self.world.py - 12.0;
        let mut cleared_pts = Vec::new();
        self.world.projectiles.retain(|p| {
            if p.friendly { return true; }
            let d2 = (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py);
            if d2 <= 125.0 * 125.0 {
                cleared_pts.push((p.x, p.y));
                false
            } else {
                true
            }
        });
        for (bx, by) in cleared_pts {
            self.spawn_burst(bx, by, 0xFFF2A6, 4);
        }
        let dmg = 4 + self.world.rooms[self.world.cur_room].biome as i32;
        for i in 0..12 {
            let ang = (i as f32 / 12.0) * std::f32::consts::TAU;
            self.world.projectiles.push(Projectile {
                x: px + ang.cos() * 12.0,
                y: py + ang.sin() * 12.0,
                vx: ang.cos() * 5.2,
                vy: ang.sin() * 5.2,
                damage: dmg,
                size: 6,
                color: 0xFFF2A6,
                friendly: true,
                bounces: 1,
                pierce: 3,
                frost: self.world.stats.frost_level > 0,
                spark: self.world.stats.chain_level > 0,
                charged: self.world.stats.sunfire_level > 0,
                life: 38,
                hit_ids: Vec::new(),
            });
        }
        self.spawn_burst(px, py, 0xFFD23F, 22);
        self.audio.trigger(Sfx::ActiveSpell);
    }

    pub fn step_frame(
        &mut self,
        input: InputState,
        dash_pressed: bool,
        spell_pressed: bool,
        slash_pressed: bool,
    ) -> Vec<i16> {
        let biome = self.world.rooms[self.world.cur_room].biome;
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

        let a_edge = a_now && !self.world.prev_a;
        let b_edge = b_now && !self.world.prev_b;
        let up_edge = up_now && !self.world.prev_up;
        let down_edge = down_now && !self.world.prev_down;
        let dash_edge = dash_pressed && !self.world.prev_dash;
        let spell_edge = spell_pressed && !self.world.prev_spell;
        let slash_edge = slash_pressed && !self.world.prev_slash;
        let start_edge = start_now && !self.world.prev_start;
        let map_edge = map_now && !self.world.prev_map;

        self.world.prev_a = a_now;
        self.world.prev_b = b_now;
        self.world.prev_up = up_now;
        self.world.prev_down = down_now;
        self.world.prev_dash = dash_pressed;
        self.world.prev_spell = spell_pressed;
        self.world.prev_slash = slash_pressed;
        self.world.prev_start = start_now;
        self.world.prev_map = map_now;

        if self.world.boss_intro > 0 && self.world.mode == Mode::Playing {
            self.world.boss_intro -= 1;
            self.world.tick = self.world.tick.wrapping_add(1);
            return self.audio.step_frame_stereo_floor(true, true, biome);
        }

        let in_boss = self.room_boss_locked();

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.show_controls {
                    if a_edge || b_edge || start_edge || map_edge || up_edge || down_edge {
                        self.world.show_controls = false;
                        self.audio.trigger(Sfx::Pickup);
                    }
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.title_cursor >= item_count { self.world.title_cursor = 0; }
                if up_edge {
                    self.world.title_cursor = (self.world.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::Pickup);
                } else if down_edge {
                    self.world.title_cursor = (self.world.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::Pickup);
                } else if a_edge || start_edge {
                    let choice = if self.meta.has_save { self.world.title_cursor } else { self.world.title_cursor + 1 };
                    match choice {
                        0 => { self.continue_from_save(); self.audio.trigger(Sfx::Pickup); }
                        1 => {
                            self.meta = MetaSave::default();
                            self.meta_dirty = true;
                            self.restart(0, true);
                            self.sync_save();
                            self.audio.trigger(Sfx::Pickup);
                        }
                        2 => { self.world.show_controls = true; self.audio.trigger(Sfx::Pickup); }
                        _ => { self.should_quit = true; self.audio.trigger(Sfx::Deflect); }
                    }
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::PauseMenu => {
                self.world.tick = self.world.tick.wrapping_add(1);
                const MENU_N: u8 = 6;
                if b_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::Pickup);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::Pickup);
                } else if up_edge {
                    self.world.pause_cursor = (self.world.pause_cursor + MENU_N - 1) % MENU_N;
                    self.audio.trigger(Sfx::Pickup);
                } else if down_edge {
                    self.world.pause_cursor = (self.world.pause_cursor + 1) % MENU_N;
                    self.audio.trigger(Sfx::Pickup);
                } else if a_edge || start_edge {
                    match self.world.pause_cursor {
                        0 => self.world.mode = Mode::Playing,
                        1 => self.world.mode = Mode::Paused,
                        2 => self.world.mode = Mode::StatsView,
                        3 => self.audio.music_enabled = !self.audio.music_enabled,
                        4 => {
                            let shrine = self.world.shrine_room;
                            let (sx, sy) = self.world.rooms[shrine].shrine.unwrap_or((210.0, 240.0));
                            self.world.mode = Mode::Playing;
                            self.world.hp = self.world.stats.max_hp;
                            self.world.spell_charges = self.world.spell_charges.max(1);
                            self.reset_regular_enemies_on_rest();
                            self.enter_room(shrine, sx, sy, None);
                        }
                        _ => {
                            self.sync_save();
                            self.world.mode = Mode::Title;
                            self.world.title_cursor = 0;
                            self.world.show_controls = false;
                        }
                    }
                    self.audio.trigger(Sfx::Pickup);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::StatsView => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::Pickup);
                } else if b_edge || start_edge || a_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::Pickup);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Paused => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if map_edge || a_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::Pickup);
                } else if b_edge || start_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::Pickup);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if start_edge || a_edge {
                    let shrine = self.world.shrine_room;
                    let (sx, sy) = self.world.rooms[shrine].shrine.unwrap_or((210.0, 240.0));
                    self.world.mode = Mode::Playing;
                    self.world.hp = self.world.stats.max_hp;
                    self.world.spell_charges = self.world.spell_charges.max(1);
                    self.world.hurt_timer = 45;
                    self.reset_regular_enemies_on_rest();
                    self.enter_room(shrine, sx, sy, None);
                    self.world.banner = Some(("RESPAWNED AT SHRINE".into(), "PROGRESS PRESERVED".into(), 0x7CF3FF, 95));
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Won => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if up_edge {
                    self.meta = MetaSave::default();
                    self.meta_dirty = true;
                    self.restart(0, true);
                } else if start_edge || a_edge {
                    self.world.mode = Mode::Playing;
                    self.world.hp = self.world.stats.max_hp;
                    self.enter_room(0, 210.0, 240.0, None);
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::Playing => {
                if start_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.world.pause_cursor = 0;
                    self.audio.trigger(Sfx::Pickup);
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
                if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::Pickup);
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
            }
        }

        self.world.tick = self.world.tick.wrapping_add(1);
        self.world.run_ticks = self.world.run_ticks.wrapping_add(1);
        self.world.room_grace = self.world.room_grace.saturating_sub(1);
        self.world.room_toast = self.world.room_toast.saturating_sub(1);
        self.world.boss_dps_bucket = (self.world.boss_dps_bucket - 0.14 - biome as f32 * 0.04).max(0.0);
        if self.world.chrono_slow > 0 { self.world.chrono_slow -= 1; }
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

        if spell_edge && self.world.spell_charges > 0 {
            self.cast_active_spell();
        }
        if self.world.hurt_timer > 0 { self.world.hurt_timer -= 1; }
        if self.world.cast_anim > 0 { self.world.cast_anim -= 1; }
        if self.world.muzzle_flash > 0 { self.world.muzzle_flash -= 1; }
        if self.world.fire_cd > 0 { self.world.fire_cd -= 1; }
        if self.world.slash_cd > 0 { self.world.slash_cd -= 1; }
        if self.world.dash_cd > 0 { self.world.dash_cd -= 1; }
        if self.world.on_ground {
            self.world.coyote = 5;
            self.world.air_jumps_left = self.world.stats.air_jumps;
        } else if self.world.coyote > 0 {
            self.world.coyote -= 1;
        }
        if a_edge { self.world.jump_buf = 5; } else if self.world.jump_buf > 0 { self.world.jump_buf -= 1; }

        if dash_edge && self.world.dash_timer == 0 && self.world.dash_cd == 0 {
            if right_now { self.world.facing_right = true; }
            if left_now { self.world.facing_right = false; }
            self.world.dash_timer = 9;
            self.world.dash_cd = self.world.stats.dash_cd;
            self.world.vy = 0.0;
            self.world.shockwaves.push((self.world.px, self.world.py - 12.0, 10, 0xFFE26A));
            self.spawn_dust(self.world.px, self.world.py, if self.world.facing_right { -1.0 } else { 1.0 }, 5);
            self.audio.trigger(Sfx::Dash);
        }

        if self.world.dash_timer > 0 {
            self.world.dash_timer -= 1;
            self.world.vx = if self.world.facing_right { 5.4 } else { -5.4 };
            self.world.vy = 0.0;
            if self.world.tick % 2 == 0 {
                self.world.afterimages.push((self.world.px, self.world.py, self.world.facing_right, 8));
            }
        } else if right_now && !left_now {
            self.world.facing_right = true;
            self.world.vx = self.world.stats.move_speed;
            if self.world.on_ground && self.world.tick % 9 == 0 {
                self.spawn_dust(self.world.px - 4.0, self.world.py, -1.0, 1);
            }
        } else if left_now && !right_now {
            self.world.facing_right = false;
            self.world.vx = -self.world.stats.move_speed;
            if self.world.on_ground && self.world.tick % 9 == 0 {
                self.spawn_dust(self.world.px + 4.0, self.world.py, 1.0, 1);
            }
        } else {
            self.world.vx = 0.0;
        }

        if self.world.jump_buf > 0 {
            if self.world.coyote > 0 {
                self.world.vy = JUMP_VEL;
                self.world.on_ground = false;
                self.world.coyote = 0;
                self.world.jump_buf = 0;
                self.world.dash_timer = 0;
                self.audio.trigger(Sfx::Jump);
            } else if self.world.air_jumps_left > 0 {
                self.world.air_jumps_left -= 1;
                self.world.vy = JUMP_VEL * 0.94;
                self.world.jump_buf = 0;
                self.audio.trigger(Sfx::Jump);
                self.spawn_burst(self.world.px, self.world.py, 0xA4F5FF, 6);
            }
        }
        if !a_now && self.world.vy < -2.6 { self.world.vy *= 0.80; }
        if self.world.dash_timer == 0 {
            self.world.vy = (self.world.vy + GRAVITY).min(MAX_FALL);
        }

        // Staff Slash / Pogo (Hollow Knight feel!)
        if slash_edge && self.world.slash_cd == 0 && self.world.slash.is_none() {
            let dir = if down_now && !self.world.on_ground {
                SlashDir::Down
            } else if up_now {
                SlashDir::Up
            } else if self.world.facing_right {
                SlashDir::Right
            } else {
                SlashDir::Left
            };
            self.world.slash = Some(SlashArc { dir, timer: 8, hit_ids: Vec::new(), pogoed: false });
            self.world.slash_cd = 15;
            self.audio.trigger(Sfx::Slash);
        }

        // Mega Man ranged Cast + Sunfire Core auto-charge!
        if b_now && self.world.fire_cd == 0 {
            self.fire_volley(left_now, right_now, up_now, down_now, false);
        }
        if self.world.stats.sunfire_level > 0 {
            if b_now {
                self.world.charge_ticks = self.world.charge_ticks.saturating_add(1);
                if self.world.charge_ticks >= 60 {
                    self.world.charge_ticks = 0;
                    self.fire_volley(left_now, right_now, up_now, down_now, true);
                }
            } else if self.world.charge_ticks > 0 {
                self.world.charge_ticks = self.world.charge_ticks.saturating_sub(2);
            }
        } else {
            self.world.charge_ticks = 0;
        }

        let hw = 6.0;
        let h = 22.0;
        let was_on_ground = self.world.on_ground;
        let fall_vel = self.world.vy;
        self.world.px += self.world.vx;
        self.resolve_x(hw, h);
        let prev_y = self.world.py;
        self.world.py += self.world.vy;
        self.world.on_ground = false;
        self.resolve_y(hw, h, prev_y, down_now);
        if !was_on_ground && self.world.on_ground && fall_vel > 2.2 {
            self.spawn_dust(self.world.px, self.world.py, 0.0, 5);
            self.audio.trigger(Sfx::Land);
        }
        self.update_camera();

        if !self.room_boss_locked() && self.world.room_grace == 0 {
            self.check_doors(down_now);
        }

        // Save Shrine rest (heals full, refills Nova, saves, resets regular enemies!)
        if let Some((sx, sy)) = self.world.rooms[self.world.cur_room].shrine {
            if up_edge && (self.world.px - sx).abs() < 26.0 && (self.world.py - sy).abs() < 32.0 {
                self.world.shrine_room = self.world.cur_room;
                self.world.hp = self.world.stats.max_hp;
                self.world.soul_hp = self.world.soul_hp.max(1);
                self.world.spell_charges = self.world.spell_charges.max(2);
                self.world.nova_soul = 0;
                self.reset_regular_enemies_on_rest();
                self.sync_save();
                self.world.banner = Some(("SHRINE RESTORED".into(), "HP FULL  ·  GAME SAVED".into(), 0x57E37A, 110));
                self.spawn_burst(sx, sy - 16.0, 0x57E37A, 18);
                self.audio.trigger(Sfx::ItemGet);
            }
        }

        // Pedestals & Hollow Knight-style Merchant purchases (UP to take/buy!)
        let mut claimed = None;
        for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter().enumerate() {
            if !p.taken && up_edge && (self.world.px - p.x).abs() < 22.0 && (self.world.py - p.y).abs() < 32.0 {
                if p.price == 0 || self.world.gold >= p.price {
                    claimed = Some((i, p.kind, p.price, p.shop_bit));
                    break;
                } else {
                    self.world.dmg_pops.push(DamagePop {
                        x: p.x,
                        y: p.y - 36.0,
                        text: format!("NEED {}G", p.price),
                        color: 0xFF6B6B,
                        life: 32,
                    });
                    self.audio.trigger(Sfx::Deflect);
                }
            }
        }
        if let Some((idx, kind, cost, sbit)) = claimed {
            self.world.gold = self.world.gold.saturating_sub(cost);
            if sbit.is_some() || cost == 0 {
                self.world.rooms[self.world.cur_room].pedestals[idx].taken = true;
            }
            if let Some(sb) = sbit {
                self.world.shop_bought |= 1u8 << sb;
            }
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::HeartPotion => {
                    self.world.hp = self.world.stats.max_hp;
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
                PedestalKind::SoulOrb => {
                    self.world.soul_hp = (self.world.soul_hp + 2).min(6);
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 12);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
                PedestalKind::NovaFlask => {
                    self.world.spell_charges = 3;
                    self.world.nova_soul = 0;
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFFD23F, 14);
                    self.audio.trigger(Sfx::ItemGet);
                    self.sync_save();
                }
            }
        }

        // Breakable urns via dash
        if self.world.dash_timer > 0 {
            let cur = self.world.cur_room;
            let mut broke = Vec::new();
            for u in &mut self.world.rooms[cur].urns {
                if !u.broken && (self.world.px - u.x).abs() < 16.0 && (self.world.py - u.y).abs() < 24.0 {
                    u.broken = true;
                    broke.push((u.x, u.y));
                }
            }
            for (ux, uy) in broke { self.on_urn_broken(ux, uy); }
        }

        self.update_slash();
        self.update_shield_orbs();
        self.update_enemies(hw, h);
        self.update_projectiles();
        self.update_pickups();
        self.update_particles();
        self.world.arcs.retain_mut(|a| if a.life > 1 { a.life -= 1; true } else { false });
        self.world.dmg_pops.retain_mut(|d| { d.y -= 0.45; if d.life > 1 { d.life -= 1; true } else { false } });
        self.world.afterimages.retain_mut(|a| if a.3 > 1 { a.3 -= 1; true } else { false });
        self.world.shockwaves.retain_mut(|s| if s.2 > 1 { s.2 -= 1; true } else { false });

        // Room clear / Boss Boon + Seal reward!
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            self.world.rooms[cur].cleared = true;
            if let Some(bid) = self.world.rooms[cur].boss_id {
                self.world.bosses_defeated |= 1u8 << bid;
                let seal_opt = self.world.rooms[cur].seal_bit;
                let boon_opt = self.world.rooms[cur].boss_boon;
                let bname = self.world.rooms[cur].boss_name;
                if bid == 4 {
                    self.meta.wins = self.meta.wins.saturating_add(1);
                    self.sync_save();
                    self.world.mode = Mode::Won;
                    self.audio.trigger(Sfx::BossWin);
                    self.spawn_burst(self.world.px, self.world.py - 16.0, 0xFFD23F, 36);
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                } else {
                    if let Some(sb) = seal_opt { self.world.seals |= 1u8 << sb; }
                    self.grant_item(ItemId::VitalChalice);
                    if let Some(boon) = boon_opt { self.grant_item(boon); }
                    self.world.hp = self.world.stats.max_hp;
                    self.world.spell_charges = 3;
                    let sub = match bid {
                        0 => "BOON: FROST PRISM  ·  GO RIGHT OR WEST!",
                        1 => "BOON: CHAIN SPARK + CRYPT SEAL (1/3)",
                        2 => "BOON: SUNFIRE CORE + CLOCKWORK SEAL (2/3)",
                        _ => "BOON: PRISM SPLIT + CINDER SEAL (3/3)!",
                    };
                    let title = if (self.world.seals & 0b111) == 0b111 {
                        "ALL 3 SEALS LIT! GRAND NAVE OPEN"
                    } else {
                        bname
                    };
                    self.world.banner = Some((title.into(), sub.into(), 0xFFD23F, 240));
                    self.sync_save();
                }
            } else {
                self.audio.trigger(Sfx::DoorOpen);
            }
        }

        self.audio.step_frame_stereo_floor(true, in_boss, biome)
    }

    fn update_slash(&mut self) {
        let Some(mut sl) = self.world.slash.take() else { return; };
        let (x0, y0, x1, y1) = match sl.dir {
            SlashDir::Right => (self.world.px + 6.0, self.world.py - 26.0, self.world.px + 34.0, self.world.py - 4.0),
            SlashDir::Left => (self.world.px - 34.0, self.world.py - 26.0, self.world.px - 6.0, self.world.py - 4.0),
            SlashDir::Up => (self.world.px - 14.0, self.world.py - 48.0, self.world.px + 14.0, self.world.py - 24.0),
            SlashDir::Down => (self.world.px - 14.0, self.world.py - 2.0, self.world.px + 14.0, self.world.py + 22.0),
        };
        let dmg = (self.world.stats.damage + 1).max(2);
        let frost = self.world.stats.frost_level > 0;
        let spark = self.world.stats.chain_level > 0;

        // Parry/cut enemy bullets cleanly!
        let mut parried = 0usize;
        self.world.projectiles.retain(|p| {
            if p.friendly { return true; }
            if p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 {
                parried += 1;
                false
            } else {
                true
            }
        });
        if parried > 0 {
            self.audio.trigger(Sfx::Deflect);
            self.gain_nova_soul(1);
            self.spawn_burst((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0xFFF2A6, 5);
        }

        // Break urns with Staff Slash!
        let cur = self.world.cur_room;
        let mut broke = Vec::new();
        for u in &mut self.world.rooms[cur].urns {
            if !u.broken && u.x >= x0 - 6.0 && u.x <= x1 + 6.0 && (u.y - 8.0) >= y0 - 4.0 && (u.y - 8.0) <= y1 + 4.0 {
                u.broken = true;
                broke.push((u.x, u.y));
            }
        }
        for (ux, uy) in broke { self.on_urn_broken(ux, uy); }

        // Open matching elemental gates with Staff Slash!
        if frost || spark {
            let side = match sl.dir {
                SlashDir::Left => Some((DoorSide::Left, (x0 / 16.0).floor() as i32, (self.world.py / 16.0).floor() as i32 - 1)),
                SlashDir::Right => Some((DoorSide::Right, (x1 / 16.0).floor() as i32, (self.world.py / 16.0).floor() as i32 - 1)),
                SlashDir::Up => Some((DoorSide::Up, (self.world.px / 16.0).floor() as i32, (y0 / 16.0).floor() as i32)),
                SlashDir::Down => Some((DoorSide::Down, (self.world.px / 16.0).floor() as i32, (y1 / 16.0).floor() as i32)),
            };
            if let Some((sd, gtx, gty)) = side {
                if self.side_locked_gate(sd).is_some() {
                    let probe = Projectile {
                        x: (x0 + x1) * 0.5, y: (y0 + y1) * 0.5, vx: 0.0, vy: 0.0,
                        damage: dmg, size: 6, color: 0xFFFFFF, friendly: true,
                        bounces: 0, pierce: 0, frost, spark, charged: false, life: 1, hit_ids: Vec::new(),
                    };
                    let _ = self.try_unlock_gate_hit(&probe, gtx, gty);
                }
            }
        }

        // Hit enemies (+ Hollow Knight Pogo bounce when slashing down!)
        let mut hit_list = Vec::new();
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if !e.alive || sl.hit_ids.contains(&ei) { continue; }
            let (ehw, eh) = Self::enemy_box(e.kind);
            let ey_mid = if matches!(e.kind, EnemyKind::FlutterWisp | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { e.y } else { e.y - eh * 0.5 };
            if e.x + ehw >= x0 && e.x - ehw <= x1 && ey_mid + eh * 0.5 >= y0 && ey_mid - eh * 0.5 <= y1 {
                hit_list.push(ei);
                sl.hit_ids.push(ei);
            }
        }
        for ei in hit_list {
            self.damage_enemy(ei, dmg, frost);
            self.gain_nova_soul(2);
            if sl.dir == SlashDir::Down && !sl.pogoed {
                sl.pogoed = true;
                self.world.vy = -6.2;
                self.world.air_jumps_left = self.world.stats.air_jumps;
                self.audio.trigger(Sfx::Pogo);
                self.spawn_burst(self.world.px, self.world.py + 8.0, 0xFFF2A6, 8);
            }
        }

        // Pogo off spikes too!
        if sl.dir == SlashDir::Down && !sl.pogoed {
            let ty = (y1 / 16.0).floor() as i32;
            let tx_l = (x0 / 16.0).floor() as i32;
            let tx_r = (x1 / 16.0).floor() as i32;
            if self.tile_at(tx_l, ty) == RoomTile::Spike || self.tile_at(tx_r, ty) == RoomTile::Spike {
                sl.pogoed = true;
                self.world.vy = -6.2;
                self.world.air_jumps_left = self.world.stats.air_jumps;
                self.audio.trigger(Sfx::Pogo);
                self.spawn_burst(self.world.px, y1, 0xFFE26A, 6);
            }
        }

        if sl.timer > 1 {
            sl.timer -= 1;
            self.world.slash = Some(sl);
        }
    }

    fn enemy_box(kind: EnemyKind) -> (f32, f32) {
        match kind {
            EnemyKind::IronSentinel => (18.0, 40.0),
            EnemyKind::PyroArchon => (18.0, 32.0),
            EnemyKind::SolarSovereign => (20.0, 38.0),
            _ => (10.0, 18.0),
        }
    }

    fn biome_bullet_color(biome: u32) -> u32 {
        match biome {
            2 => 0x5CEBFF, // Crypt cyan
            3 => 0xFFD23F, // Clockwork brass
            4 => 0xFF6B2B, // Cinder ember
            5 => 0xFFF2A6, // Solar light
            _ => 0xFF3377, // Citadel magenta
        }
    }

    fn fire_volley(&mut self, left: bool, right: bool, up: bool, down: bool, charged: bool) {
        let s = self.world.stats.clone();
        self.world.fire_cd = if charged { 10 } else { s.fire_cooldown.max(8) };
        self.world.cast_anim = 7;
        self.world.muzzle_flash = if charged { 4 } else { 2 };

        let mut ax: f32 = if right { 1.0 } else if left { -1.0 } else if self.world.facing_right { 1.0 } else { -1.0 };
        let mut ay: f32 = 0.0;
        if up && !left && !right { ax = 0.0; ay = -1.0; }
        else if down && !self.world.on_ground && !left && !right { ax = 0.0; ay = 1.0; }
        let len = (ax * ax + ay * ay).sqrt().max(1.0);
        let base_ang = (ay / len).atan2(ax / len);

        let count = 1 + s.extra_shots as usize;
        let raw_dmg = s.damage + if charged { 3 + s.sunfire_level as i32 * 2 } else { 0 };
        let dmg = if charged {
            raw_dmg
        } else if count >= 4 {
            ((raw_dmg as f32 * 0.55).round() as i32).max(1)
        } else if count >= 2 {
            ((raw_dmg as f32 * 0.72).round() as i32).max(1)
        } else {
            raw_dmg
        };
        let col = if charged { 0xFFF09A } else if s.frost_level > 0 { 0x6CE4FF } else if s.chain_level > 0 { 0xFFD23F } else { 0xFFB042 };
        for i in 0..count {
            let ang = base_ang + (i as f32 - (count as f32 - 1.0) * 0.5) * 0.17;
            self.world.projectiles.push(Projectile {
                x: self.world.px + ang.cos() * 11.0,
                y: self.world.py - 14.0 + ang.sin() * 6.0,
                vx: ang.cos() * (s.shot_speed + if charged { 1.4 } else { 0.0 }),
                vy: ang.sin() * (s.shot_speed + if charged { 1.4 } else { 0.0 }),
                damage: dmg,
                size: (s.shot_size + if charged { 6 } else { 0 }).min(16),
                color: col,
                friendly: true,
                bounces: s.bounces,
                pierce: s.pierce + if charged { 3 } else { 0 },
                frost: s.frost_level > 0,
                spark: s.chain_level > 0,
                charged,
                life: 78,
                hit_ids: Vec::new(),
            });
        }
        self.audio.trigger(if charged { Sfx::ChargeRelease } else { Sfx::Cast });
    }

    fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let room = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (room.w as i32, room.h as i32);
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh { return RoomTile::Solid; }
        let boss_lock = self.room_boss_locked();
        let (lr, rr, uc, dc) = (room.door_l_row as i32, room.door_r_row as i32, room.door_u_col as i32, room.door_d_col as i32);
        if tx == 0 && ty >= lr && ty <= lr + 3 && room.door_l && (boss_lock || self.side_locked_gate(DoorSide::Left).is_some()) { return RoomTile::Solid; }
        if tx == rw - 1 && ty >= rr && ty <= rr + 3 && room.door_r && (boss_lock || self.side_locked_gate(DoorSide::Right).is_some()) { return RoomTile::Solid; }
        if ty <= 1 && tx >= uc && tx <= uc + 3 && room.door_u && (boss_lock || self.side_locked_gate(DoorSide::Up).is_some()) { return RoomTile::Solid; }
        if ty >= rh - 2 && tx >= dc && tx <= dc + 3 && room.door_d && (boss_lock || self.side_locked_gate(DoorSide::Down).is_some()) { return RoomTile::Solid; }
        room.tiles[ty as usize * room.w + tx as usize]
    }

    fn resolve_x(&mut self, hw: f32, h: f32) {
        let min_ty = ((self.world.py - h + 2.0) / TILE as f32).floor() as i32;
        let max_ty = ((self.world.py - 2.0) / TILE as f32).floor() as i32;
        let room = &self.world.rooms[self.world.cur_room];
        let rw = room.w as i32;
        let boss_lock = self.room_boss_locked();
        if self.world.vx > 0.0 {
            let tx = ((self.world.px + hw) / TILE as f32).floor() as i32;
            if tx >= rw && !boss_lock && self.side_locked_gate(DoorSide::Right).is_none() && room.door_r { return; }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid { self.world.px = tx as f32 * TILE as f32 - hw; self.world.vx = 0.0; break; }
            }
        } else if self.world.vx < 0.0 {
            let tx = ((self.world.px - hw) / TILE as f32).floor() as i32;
            if tx < 0 && !boss_lock && self.side_locked_gate(DoorSide::Left).is_none() && room.door_l { return; }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid { self.world.px = (tx + 1) as f32 * TILE as f32 + hw; self.world.vx = 0.0; break; }
            }
        }
    }

    fn resolve_y(&mut self, hw: f32, h: f32, prev_y: f32, drop_through: bool) {
        let min_tx = ((self.world.px - hw + 1.5) / TILE as f32).floor() as i32;
        let max_tx = ((self.world.px + hw - 1.5) / TILE as f32).floor() as i32;
        let down_open = !self.room_boss_locked() && self.side_locked_gate(DoorSide::Down).is_none();
        let has_door_d = self.world.rooms[self.world.cur_room].door_d;
        let floor_ty = self.world.rooms[self.world.cur_room].h as i32 - 2;
        let d_col = self.world.rooms[self.world.cur_room].door_d_col as i32;
        if self.world.vy >= 0.0 {
            let ty = (self.world.py / TILE as f32).floor() as i32;
            for tx in min_tx..=max_tx {
                let t = self.tile_at(tx, ty);
                if t == RoomTile::Spike && self.world.dash_timer == 0 { self.hurt_player_dmg(1); }
                let is_exit_grate = down_open && has_door_d && ty == floor_ty && tx >= d_col && tx <= d_col + 3;
                let allow_drop = (drop_through && is_exit_grate) || (drop_through && t == RoomTile::Platform && ty != floor_ty);
                if t == RoomTile::Solid || (t == RoomTile::Platform && !allow_drop && prev_y <= ty as f32 * TILE as f32 + 4.0) {
                    self.world.py = ty as f32 * TILE as f32;
                    self.world.vy = 0.0;
                    self.world.on_ground = true;
                    break;
                }
            }
        } else {
            let ty = ((self.world.py - h) / TILE as f32).floor() as i32;
            for tx in min_tx..=max_tx {
                if self.tile_at(tx, ty) == RoomTile::Solid { self.world.py = (ty + 1) as f32 * TILE as f32 + h; self.world.vy = 0.0; break; }
            }
        }
    }

    fn on_urn_broken(&mut self, ux: f32, uy: f32) {
        self.audio.trigger(Sfx::Hit);
        self.spawn_burst(ux, uy - 8.0, 0xC97A50, 8);
        let roll = ((ux as u32).wrapping_mul(31) + self.world.tick) % 100;
        if roll < 58 {
            self.world.pickups.push(Pickup { kind: PickupKind::Coin, x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600 });
        } else if roll < 78 {
            self.world.pickups.push(Pickup { kind: PickupKind::Heart, x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600 });
        }
    }

    pub(crate) fn door_dest_kind(&self, dx: i32, dy: i32) -> RoomKind {
        let cur = &self.world.rooms[self.world.cur_room];
        self.world.rooms.iter().find(|r| r.gx == cur.gx + dx && r.gy == cur.gy + dy).map(|r| r.kind).unwrap_or(RoomKind::Combat)
    }

    fn check_doors(&mut self, down_held: bool) {
        let r = &self.world.rooms[self.world.cur_room];
        let (gx, gy) = (r.gx, r.gy);
        let room_px_w = (r.w as i32 * TILE) as f32;
        let room_px_h = (r.h as i32 * TILE) as f32;
        let in_u_x = self.world.px >= r.door_u_col as f32 * 16.0 - 4.0 && self.world.px <= (r.door_u_col as f32 + 4.0) * 16.0 + 4.0;
        let in_d_x = self.world.px >= r.door_d_col as f32 * 16.0 - 4.0 && self.world.px <= (r.door_d_col as f32 + 4.0) * 16.0 + 4.0;
        let floor_y = room_px_h - 32.0;

        let dir = if self.world.px < 4.0 && r.door_l && self.side_locked_gate(DoorSide::Left).is_none() {
            Some((gx - 1, gy, (-1, 0)))
        } else if self.world.px > room_px_w - 4.0 && r.door_r && self.side_locked_gate(DoorSide::Right).is_none() {
            Some((gx + 1, gy, (1, 0)))
        } else if self.world.py < 24.0 && r.door_u && in_u_x && self.side_locked_gate(DoorSide::Up).is_none() {
            Some((gx, gy - 1, (0, -1)))
        } else if r.door_d && in_d_x && self.side_locked_gate(DoorSide::Down).is_none() && (self.world.py > floor_y + 6.0 || (down_held && self.world.py >= floor_y - 2.0)) {
            Some((gx, gy + 1, (0, 1)))
        } else {
            None
        };
        if let Some((nx, ny, tdir)) = dir {
            if let Some(idx) = self.world.rooms.iter().position(|rr| rr.gx == nx && rr.gy == ny) {
                let d = &self.world.rooms[idx];
                let (sx, sy) = match tdir {
                    (-1, 0) => ((d.w as f32 * 16.0) - 30.0, (d.door_r_row + 4) as f32 * 16.0),
                    (1, 0) => (30.0, (d.door_l_row + 4) as f32 * 16.0),
                    (0, -1) => ((d.door_d_col + 2) as f32 * 16.0, (d.h - 2) as f32 * 16.0 - 8.0),
                    _ => ((d.door_u_col + 2) as f32 * 16.0, 44.0),
                };
                self.enter_room(idx, sx, sy, Some(tdir));
            }
        }
    }

    fn update_shield_orbs(&mut self) {
        let n = self.world.stats.shield_orbs;
        if n == 0 { return; }
        let base_ang = self.world.tick as f32 * 0.09;
        let mut hit_enemies = Vec::new();
        for i in 0..n {
            let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
            let ox = self.world.px + ang.cos() * 26.0;
            let oy = self.world.py - 12.0 + ang.sin() * 26.0;
            self.world.projectiles.retain(|p| p.friendly || ((p.x - ox).abs() > 8.0 || (p.y - oy).abs() > 8.0));
            if self.world.tick % 18 == 0 {
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if e.alive && (e.x - ox).abs() < 14.0 && ((e.y - 10.0) - oy).abs() < 14.0 { hit_enemies.push(ei); }
                }
            }
        }
        for ei in hit_enemies { self.damage_enemy(ei, 1, false); }
    }

    /// Unified grounded gravity + platform/floor landing helper shared by all walking/hopping enemies!
    fn step_grounded_enemy(e: &mut Enemy, tiles: &[RoomTile], rw: i32, rh: i32, grav: f32, spd: f32) -> bool {
        let support = |x: f32, y: f32| {
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            if tx < 0 || tx >= rw || ty < 0 || ty >= rh { return true; }
            matches!(tiles[ty as usize * rw as usize + tx as usize], RoomTile::Solid | RoomTile::Platform)
        };
        if !support(e.x, e.y + 1.0) || e.vy < 0.0 {
            e.vy = (e.vy + grav * spd).min(6.0);
            let prev_y = e.y;
            e.y += e.vy * spd;
            if e.vy >= 0.0 {
                let ty = (e.y / 16.0).floor() as i32;
                if support(e.x, e.y) && prev_y <= ty as f32 * 16.0 + 6.0 {
                    e.y = ty as f32 * 16.0;
                    e.vy = 0.0;
                    return true;
                }
            }
            let floor_y = (rh - 2) as f32 * 16.0;
            if e.y >= floor_y {
                e.y = floor_y;
                e.vy = 0.0;
                return true;
            }
            false
        } else {
            e.vy = 0.0;
            true
        }
    }

    fn update_enemies(&mut self, hw: f32, h: f32) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.45 } else { 1.0 };
        let r_ref = &self.world.rooms[self.world.cur_room];
        let biome = r_ref.biome;
        let bcol = Self::biome_bullet_color(biome);
        let (rw, rh) = (r_ref.w as i32, r_ref.h as i32);
        let tiles_ref = &r_ref.tiles;
        let room_px_w = (rw * TILE) as f32;
        let cam_mid_x = self.world.cam_x + SCREEN_W as f32 * 0.5;
        let cam_mid_y = self.world.cam_y + SCREEN_H as f32 * 0.5;
        let b_spd_base = (1.95 + (biome as f32 - 1.0) * 0.34).min(3.9);
        let px = self.world.px;
        let py = self.world.py;
        let mut shots = Vec::new();
        let mut hurt_dmg = 0;

        let is_support = |x: f32, y: f32| {
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            if tx < 0 || tx >= rw || ty < 0 || ty >= rh { return true; }
            matches!(tiles_ref[ty as usize * rw as usize + tx as usize], RoomTile::Solid | RoomTile::Platform)
        };
        let is_wall = |x: f32, y: f32| {
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            if tx < 0 || tx >= rw || ty < 0 || ty >= rh { return true; }
            tiles_ref[ty as usize * rw as usize + tx as usize] == RoomTile::Solid
        };

        for e in &mut self.world.enemies {
            if !e.alive { continue; }
            if (e.x - cam_mid_x).abs() > 300.0 || (e.y - cam_mid_y).abs() > 210.0 { continue; }
            if e.hurt_flash > 0 { e.hurt_flash -= 1; }
            if e.chill > 0 { e.chill -= 1; }
            let is_boss = matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign);
            let enrage = is_boss && e.hp <= e.max_hp / 2;
            let raw_slow: f32 = slow_mult * if e.chill > 0 { 0.55 } else { 1.0 };
            let eff_slow = if is_boss { raw_slow.max(0.68) } else { raw_slow };
            let spd = eff_slow * if e.is_elite { 1.22 } else { 1.0 } * if enrage { 1.32 } else { 1.0 };
            e.telegraph = false;

            match e.kind {
                EnemyKind::HardHat => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    let cycle = e.timer % 140;
                    e.shielded = cycle < 46;
                    e.telegraph = (62..88).contains(&cycle);
                    if Self::step_grounded_enemy(e, tiles_ref, rw, rh, 0.28, spd) && !e.shielded {
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        let nx = (e.x + dir * 0.55 * spd).clamp(32.0, room_px_w - 32.0);
                        if is_support(nx + dir * 8.0, e.y + 2.0) && !is_wall(nx + dir * 9.0, e.y - 8.0) { e.x = nx; }
                        if cycle == 88 {
                            for dy in [-0.25f32, 0.0, 0.25] {
                                shots.push(Projectile {
                                    x: e.x + dir * 8.0, y: e.y - 9.0,
                                    vx: dir * b_spd_base, vy: dy * b_spd_base,
                                    damage: 1, size: 5, color: bcol, friendly: false,
                                    bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 190, hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
                EnemyKind::Gargoyle => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    e.telegraph = (72..102).contains(&e.timer);
                    let _ = Self::step_grounded_enemy(e, tiles_ref, rw, rh, 0.28, spd);
                    if e.timer >= 102 {
                        e.timer = 0;
                        let (dx, dy) = (px - e.x, (py - 11.0) - (e.y - 12.0));
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        let s = b_spd_base * 1.15;
                        shots.push(Projectile {
                            x: e.x, y: e.y - 12.0, vx: (dx / len) * s, vy: (dy / len) * s,
                            damage: 1, size: 5, color: bcol, friendly: false,
                            bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 190, hit_ids: Vec::new(),
                        });
                    }
                }
                EnemyKind::FlutterWisp => {
                    e.timer = e.timer.wrapping_add(1);
                    let (dx, dy) = (px - e.x, (py - 20.0) - e.y);
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    let pause = if (e.timer % 90) < 20 { 0.25 } else { 1.0 };
                    e.x = (e.x + (dx / len) * 0.65 * spd * pause).clamp(24.0, room_px_w - 24.0);
                    e.y = (e.y + (dy / len) * 0.45 * spd * pause + (e.timer as f32 * 0.1).sin() * 0.35).clamp(40.0, (rh - 3) as f32 * 16.0);
                }
                EnemyKind::HopSlime => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    if Self::step_grounded_enemy(e, tiles_ref, rw, rh, 0.24, spd) {
                        e.vx = 0.0;
                        let wait = e.timer % 68;
                        e.telegraph = (38..67).contains(&wait);
                        if wait >= 66 {
                            let dir = if px < e.x { -1.0 } else { 1.0 };
                            e.vx = dir * 1.42 * if e.is_elite { 1.2 } else { 1.0 };
                            e.vy = -4.6;
                        }
                    } else {
                        let nx = (e.x + e.vx * spd).clamp(28.0, room_px_w - 28.0);
                        if !is_wall(nx, e.y - 8.0) { e.x = nx; }
                    }
                }
                EnemyKind::IronSentinel => {
                    // Fixed double-enrage bug: timer always ticks +1; enrage only trims period 136 -> 112 (~1.21x tempo)
                    e.timer = e.timer.wrapping_add(1);
                    let dir = if px < e.x { -1.0 } else { 1.0 };
                    let period = if enrage { 112 } else { 136 };
                    let cyc = e.timer % period;
                    // Generous 32-frame crouch/squash + blazing visor + '!' telegraph!
                    let jump_at = if enrage { 42 } else { 46 };
                    let fire_at = if enrage { 88 } else { 102 };
                    e.telegraph = (jump_at - 32..jump_at).contains(&cyc) || (fire_at - 32..fire_at).contains(&cyc);
                    let m_spd = if enrage { eff_slow * 1.16 } else { eff_slow };
                    if Self::step_grounded_enemy(e, tiles_ref, rw, rh, 0.28, m_spd) { e.vx *= 0.84; }
                    e.x = (e.x + e.vx * m_spd).clamp(40.0, room_px_w - 40.0);
                    if cyc == jump_at {
                        e.vy = -5.8;
                        e.vx = dir * if enrage { 2.3 } else { 1.85 };
                    } else if cyc == fire_at {
                        let ang = ((py - 12.0) - (e.y - 24.0)).atan2(px - e.x);
                        let bs = (b_spd_base * 1.02).min(2.9);
                        let spread: &[f32] = if enrage { &[-0.36, -0.12, 0.12, 0.36] } else { &[-0.28, 0.0, 0.28] };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x, y: e.y - 24.0, vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                damage: 1, size: 6, color: bcol, friendly: false,
                                bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 190, hit_ids: Vec::new(),
                            });
                        }
                    }
                }
                EnemyKind::PyroArchon => {
                    e.timer = e.timer.wrapping_add(1);
                    let period = if enrage { 78 } else { 116 };
                    let cyc = e.timer % period;
                    e.telegraph = cyc + 20 >= period;
                    e.vx += 0.024 * spd;
                    e.x = room_px_w * 0.5 + e.vx.sin() * 145.0;
                    e.y = 104.0 + (e.vx * 2.0).sin() * 24.0;
                    if cyc == 0 {
                        let count = if enrage { 12 } else { 8 };
                        let bs = (b_spd_base * 1.1).min(3.1);
                        for k in 0..count {
                            let ang = e.vx * 1.7 + (k as f32 / count as f32) * std::f32::consts::TAU;
                            shots.push(Projectile {
                                x: e.x, y: e.y, vx: ang.cos() * bs, vy: ang.sin() * bs,
                                damage: 1, size: 5, color: bcol, friendly: false,
                                bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 190, hit_ids: Vec::new(),
                            });
                        }
                    }
                }
                EnemyKind::SolarSovereign => {
                    e.timer = e.timer.wrapping_add(1);
                    let period = if enrage { 64 } else { 96 };
                    let cyc = e.timer % period;
                    let wave = (e.timer / period) % 2;
                    e.telegraph = cyc + 18 >= period;
                    e.vx += 0.020 * spd;
                    e.x = room_px_w * 0.5 + e.vx.sin() * 140.0;
                    e.y = 104.0 + (e.vx * 1.5).sin() * 20.0;
                    if cyc == 0 {
                        let bs = (b_spd_base * 1.12).min(3.4);
                        if wave == 0 {
                            let ang = ((py - 12.0) - e.y).atan2(px - e.x);
                            let n = if enrage { 7 } else { 5 };
                            for i in 0..n {
                                let off = (i as f32 - (n as f32 - 1.0) * 0.5) * 0.22;
                                shots.push(Projectile {
                                    x: e.x, y: e.y, vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                    damage: 1, size: 6, color: 0xFFD23F, friendly: false,
                                    bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 200, hit_ids: Vec::new(),
                                });
                            }
                        } else {
                            let count = if enrage { 14 } else { 10 };
                            for k in 0..count {
                                let ang = e.vx * 2.1 + (k as f32 / count as f32) * std::f32::consts::TAU;
                                shots.push(Projectile {
                                    x: e.x, y: e.y, vx: ang.cos() * (bs * 0.92), vy: ang.sin() * (bs * 0.92),
                                    damage: 1, size: 5, color: 0xFF7B29, friendly: false,
                                    bounces: 0, pierce: 0, frost: false, spark: false, charged: false, life: 200, hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
            }

            let (ehw, eh) = Self::enemy_box(e.kind);
            let ey_mid = if matches!(e.kind, EnemyKind::FlutterWisp | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { e.y } else { e.y - eh * 0.5 };
            if self.world.dash_timer == 0 && (px - e.x).abs() < hw + ehw - 2.0 && ((py - h * 0.5) - ey_mid).abs() < h * 0.5 + eh * 0.5 - 2.0 {
                let heavy = e.is_elite || e.kind == EnemyKind::SolarSovereign;
                hurt_dmg = hurt_dmg.max(if heavy { 2 } else { 1 });
            }
        }
        self.world.projectiles.extend(shots);
        if hurt_dmg > 0 { self.hurt_player_dmg(hurt_dmg); }
    }

    fn try_unlock_gate_hit(&mut self, pr: &Projectile, tx: i32, ty: i32) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (r.w as i32, r.h as i32);
        let (lr, rr, uc, dc) = (r.door_l_row as i32, r.door_r_row as i32, r.door_u_col as i32, r.door_d_col as i32);
        let side = if tx <= 0 && ty >= lr && ty <= lr + 3 { DoorSide::Left }
            else if tx >= rw - 1 && ty >= rr && ty <= rr + 3 { DoorSide::Right }
            else if ty <= 1 && tx >= uc && tx <= uc + 3 { DoorSide::Up }
            else if ty >= rh - 2 && tx >= dc && tx <= dc + 3 { DoorSide::Down }
            else { return false; };
        let Some((kind, flag_id)) = self.side_locked_gate(side) else { return false; };
        if kind == GateKind::ThreeSeals {
            self.audio.trigger(Sfx::Deflect);
            self.world.dmg_pops.push(DamagePop { x: pr.x.clamp(48.0, 432.0), y: pr.y.clamp(32.0, 224.0), text: format!("{}/3 SEALS", self.world.seals_count()), color: 0xFFF2A6, life: 40 });
            return true;
        }
        let ok = match kind {
            GateKind::Frost => pr.frost,
            GateKind::Spark => pr.spark,
            GateKind::Solar => pr.charged,
            GateKind::ThreeSeals => false,
        };
        if ok {
            self.world.gates_open |= 1u8 << flag_id;
            self.sync_save();
            self.world.shake = 7;
            self.audio.trigger(Sfx::BossWin);
            self.spawn_burst(pr.x, pr.y, kind.color(), 20);
            self.world.banner = Some((format!("{} GATE OPENED!", kind.label()), "SHORTCUT PERMANENTLY UNLOCKED".into(), kind.color(), 120));
        } else {
            self.audio.trigger(Sfx::Deflect);
            self.world.dmg_pops.push(DamagePop { x: pr.x.clamp(56.0, 424.0), y: pr.y.clamp(32.0, 224.0), text: kind.hint().into(), color: kind.color(), life: 42 });
        }
        true
    }

    fn update_projectiles(&mut self) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.42 } else { 1.0 };
        let mut alive = Vec::with_capacity(self.world.projectiles.len());
        let mut hits = Vec::new();
        let mut deflected = false;
        let mut hurt = false;
        let mut broken_urns = Vec::new();
        let mut deflect_pops = Vec::new();

        for mut pr in std::mem::take(&mut self.world.projectiles) {
            if pr.life == 0 { continue; }
            pr.life -= 1;
            let step = if pr.friendly { 1.0 } else { slow_mult };
            let (nx, ny) = (pr.x + pr.vx * step, pr.y + pr.vy * step);
            let (tx_new, ty_cur, tx_cur, ty_new) = ((nx / 16.0).floor() as i32, (pr.y / 16.0).floor() as i32, (pr.x / 16.0).floor() as i32, (ny / 16.0).floor() as i32);
            let hit_x = self.tile_at(tx_new, ty_cur) == RoomTile::Solid;
            let hit_y = self.tile_at(tx_cur, ty_new) == RoomTile::Solid;
            if hit_x || hit_y {
                if pr.friendly && self.try_unlock_gate_hit(&pr, if hit_x { tx_new } else { tx_cur }, if hit_x { ty_cur } else { ty_new }) {
                    continue;
                }
                if pr.friendly && pr.bounces > 0 {
                    pr.bounces -= 1;
                    if hit_x { pr.vx = -pr.vx; }
                    if hit_y { pr.vy = -pr.vy; }
                } else {
                    continue;
                }
            } else {
                pr.x = nx; pr.y = ny;
            }

            if pr.friendly {
                let cur_r = self.world.cur_room;
                for u in &mut self.world.rooms[cur_r].urns {
                    if !u.broken && (pr.x - u.x).abs() < 12.0 && (pr.y - (u.y - 8.0)).abs() < 14.0 {
                        u.broken = true;
                        broken_urns.push((u.x, u.y));
                    }
                }
                let mut remove = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive || pr.hit_ids.contains(&ei) { continue; }
                    let (ehw, eh) = Self::enemy_box(e.kind);
                    let ey_mid = if matches!(e.kind, EnemyKind::FlutterWisp | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { e.y } else { e.y - eh * 0.5 };
                    if (pr.x - e.x).abs() < ehw + pr.size as f32 * 0.5 && (pr.y - ey_mid).abs() < eh * 0.5 + pr.size as f32 * 0.5 {
                        if e.shielded && !pr.charged {
                            deflected = true;
                            deflect_pops.push((e.x, e.y - 20.0));
                            remove = true;
                        } else {
                            hits.push((ei, pr.damage, pr.frost));
                            pr.hit_ids.push(ei);
                            if pr.pierce > 0 { pr.pierce -= 1; } else { remove = true; }
                        }
                        break;
                    }
                }
                if !remove { alive.push(pr); }
            } else if self.world.dash_timer == 0 && (pr.x - self.world.px).abs() < 6.0 + pr.size as f32 * 0.5 && (pr.y - (self.world.py - 11.0)).abs() < 10.0 + pr.size as f32 * 0.5 {
                hurt = true;
            } else {
                alive.push(pr);
            }
        }
        self.world.projectiles = alive;
        if deflected { self.audio.trigger(Sfx::Deflect); }
        for (dx, dy) in deflect_pops { self.world.dmg_pops.push(DamagePop { x: dx, y: dy, text: "DINK".into(), color: 0xB8C6DB, life: 22 }); }
        for (ux, uy) in broken_urns { self.on_urn_broken(ux, uy); }
        for (ei, dmg, frost) in hits {
            self.damage_enemy(ei, dmg, frost);
            self.gain_nova_soul(1);
        }
        if hurt { self.hurt_player_dmg(1); }
    }

    fn damage_enemy(&mut self, idx: usize, dmg: i32, frost: bool) {
        let mut killed = None;
        let mut pop_pos = None;
        let mut chain_src = None;
        let mut shown_dmg = dmg;
        let biome = self.world.rooms[self.world.cur_room].biome;
        let room_px_w = (self.world.rooms[self.world.cur_room].w as i32 * TILE) as f32;
        if let Some(e) = self.world.enemies.get_mut(idx) {
            if !e.alive { return; }
            let is_boss = matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign);
            let eff_dmg = if is_boss {
                let cap = 4 + biome as i32;
                let max_div = if biome <= 1 { 0.7 } else { 2.0 };
                let armor_div = 1.0 + (self.world.boss_dps_bucket / (16.0 + biome as f32 * 4.0)).min(max_div);
                let d = ((dmg.min(cap) as f32) / armor_div).round().max(1.0) as i32;
                self.world.boss_dps_bucket += d as f32;
                d
            } else { dmg };
            shown_dmg = eff_dmg;
            e.hp -= eff_dmg;
            e.hurt_flash = 5;
            if frost { e.chill = 100; }
            if !is_boss {
                let kdir = if e.x >= self.world.px { 1.0 } else { -1.0 };
                e.x = (e.x + kdir * 3.0).clamp(28.0, room_px_w - 28.0);
            }
            pop_pos = Some((e.x, e.y - if is_boss { 36.0 } else { 22.0 }));
            chain_src = Some((e.x, e.y - 10.0));
            if e.hp <= 0 { e.alive = false; killed = Some((e.x, e.y - 10.0, is_boss)); }
        }
        if let Some((px, py)) = pop_pos {
            self.spawn_burst(px, py + 12.0, if frost { 0x9DEFFF } else { 0xFFF2A6 }, 4);
            self.world.dmg_pops.push(DamagePop { x: px, y: py, text: format!("{shown_dmg}"), color: if frost { 0x7CF3FF } else if shown_dmg >= 3 { 0xFFD23F } else { 0xFFB042 }, life: 24 });
        }
        if self.world.stats.chain_level > 0 {
            if let Some((sx, sy)) = chain_src {
                let target = self.world.enemies.iter().enumerate()
                    .filter(|&(oi, oe)| oi != idx && oe.alive)
                    .map(|(oi, oe)| (oi, (oe.x - sx).powi(2) + ((oe.y - 10.0) - sy).powi(2)))
                    .filter(|&(_, d2)| d2 < 120.0 * 120.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((ti, _)) = target {
                    let (tx, ty) = (self.world.enemies[ti].x, self.world.enemies[ti].y - 10.0);
                    self.world.arcs.push(LightningArc { x0: sx, y0: sy, x1: tx, y1: ty, life: 10 });
                    self.world.enemies[ti].hp -= 1;
                    self.world.enemies[ti].hurt_flash = 4;
                    if self.world.enemies[ti].hp <= 0 {
                        self.world.enemies[ti].alive = false;
                        self.spawn_burst(tx, ty, 0x6EF7FF, 8);
                    }
                }
            }
        }
        if let Some((ex, ey, is_boss)) = killed {
            self.world.shake = if is_boss { 10 } else { 3 };
            self.world.hitstop = if is_boss { 6 } else { 2 };
            self.world.shockwaves.push((ex, ey, if is_boss { 18 } else { 10 }, if is_boss { 0xFFF2A6 } else { 0xFFB042 }));
            self.audio.trigger(Sfx::Kill);
            self.spawn_burst(ex, ey, 0xFFB042, if is_boss { 28 } else { 12 });
            if !is_boss {
                let roll = self.world.tick % 100;
                if roll < 75 {
                    let n_coins = if roll < 20 { 3 } else { 2 };
                    for k in 0..n_coins {
                        self.world.pickups.push(Pickup {
                            kind: if k == 0 && roll < 14 { PickupKind::Heart } else { PickupKind::Coin },
                            x: ex, y: ey, vx: (k as f32 - 0.8) * 0.9, vy: -2.4, life: 540,
                        });
                    }
                }
            }
        } else {
            self.audio.trigger(Sfx::Hit);
        }
    }

    fn update_pickups(&mut self) {
        let (px, py) = (self.world.px, self.world.py - 10.0);
        let room_px_w = (self.world.rooms[self.world.cur_room].w as i32 * TILE) as f32;
        let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
        let mut healed = 0;
        let mut gained_gold = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in self.world.pickups.drain(..) {
            if pk.life == 0 { continue; }
            pk.life -= 1;
            let (dx, dy) = (px - pk.x, py - pk.y);
            let d = (dx * dx + dy * dy).sqrt();
            if pk.kind == PickupKind::Coin && d < 58.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.42;
                pk.vy += (dy / d) * 0.42;
            } else {
                pk.vy = (pk.vy + 0.25).min(5.0);
                pk.vx *= 0.94;
            }
            pk.x = (pk.x + pk.vx).clamp(24.0, room_px_w - 24.0);
            pk.y += pk.vy;
            if pk.y >= floor_y { pk.y = floor_y; pk.vy = 0.0; }
            if (pk.x - px).abs() < 13.0 && (pk.y - py).abs() < 16.0 {
                match pk.kind { PickupKind::Coin => gained_gold += 1, PickupKind::Heart => healed += 2 }
            } else { keep.push(pk); }
        }
        self.world.pickups = keep;
        if gained_gold > 0 { self.world.gold += gained_gold; self.audio.trigger(Sfx::Pickup); }
        if healed > 0 { self.world.hp = (self.world.hp + healed).min(self.world.stats.max_hp); self.audio.trigger(Sfx::Pickup); }
    }

    fn hurt_player_dmg(&mut self, dmg: i32) {
        if self.world.hurt_timer > 0 || self.world.mode != Mode::Playing { return; }
        self.world.hurt_timer = 46;
        self.world.vy = -3.8;
        self.world.shake = 5 + dmg.min(2) as u8;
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
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFFB042, 22);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFF7B7B, 8);
        }
    }

    fn spawn_dust(&mut self, x: f32, y: f32, dir: f32, count: usize) {
        for i in 0..count {
            let spread = if dir == 0.0 { if i % 2 == 0 { -1.0 } else { 1.0 } } else { dir };
            self.world.particles.push(Particle {
                x: x + spread * 2.0, y: y - 1.5,
                vx: spread * (0.55 + i as f32 * 0.28), vy: -0.6 - (i as f32 % 3.0) * 0.25,
                color: if i % 2 == 0 { 0xD4C8E8 } else { 0x8F82A8 }, life: 10 + i as u16 * 2, size: if i % 2 == 0 { 3 } else { 2 },
            });
        }
    }

    fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.5;
            self.world.particles.push(Particle { x, y, vx: ang.cos() * spd, vy: ang.sin() * spd - 0.8, color, life: 14 + (i as u16 % 12), size: if i % 3 == 0 { 3 } else { 2 } });
        }
    }

    fn update_particles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.particles.len());
        for mut pt in self.world.particles.drain(..) {
            pt.x += pt.vx; pt.y += pt.vy; pt.vy += 0.14;
            if pt.life > 1 { pt.life -= 1; keep.push(pt); }
        }
        self.world.particles = keep;
    }
}
