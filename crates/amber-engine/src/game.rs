//! Amber Mage Metroidvania Engine: 19 handcrafted interconnected rooms across 5 biomes,
//! ability gates (Double Jump, Frost, Chain Spark, Sunfire Charge, 3-Seal Grand Gate),
//! Save Shrines, persistent world saves, flickering wall torches, and a live Pause Map.

use std::collections::VecDeque;

use crate::art::{draw_biome_backdrop, draw_room_tiles, draw_vignette};
use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::items::{draw_coin_icon, draw_item_icon, ItemId, Stats, Synergy};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, RoomTile, TILE};
use crate::sprites::{
    draw_gargoyle, draw_hardhat, draw_iron_sentinel, draw_mage_themed, draw_pedestal,
    draw_pyro_archon, draw_slime, draw_solar_sovereign, draw_urn, draw_wisp,
};
use crate::traits::{btn, InputState};
use crate::world::{build_world, DoorSide, GateKind, WorldRoom};

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 6.8;
const JUMP_VEL: f32 = -6.9;
const REWIND_CAP: usize = 600;
const TRANS_FRAMES: u8 = 12;

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub timer: u16,
    pub spawn_in: u8,
    pub is_elite: bool,
    pub shielded: bool,
    pub telegraph: bool,
    pub chill: u8,
    pub hurt_flash: u8,
}

#[derive(Debug, Clone)]
pub struct LightningArc {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub life: u8,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub damage: i32,
    pub size: i32,
    pub color: u32,
    pub friendly: bool,
    pub bounces: u8,
    pub pierce: u8,
    pub sawblade: bool,
    pub frost: bool,
    pub spark: bool,
    pub cluster: u8,
    pub homing: u8,
    pub charged: bool,
    pub life: u16,
    pub hit_ids: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Coin,
    Heart,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub kind: PickupKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: u16,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u32,
    pub life: u16,
    pub size: i32,
}

#[derive(Debug, Clone)]
pub struct DamagePop {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u32,
    pub life: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    Playing,
    PauseMenu,
    StatsView,
    Paused, // World Map
    Dead,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MageClass {
    Amber,
    Frost,
    Storm,
}

impl MageClass {
    pub const ALL: [MageClass; 3] = [MageClass::Amber, MageClass::Frost, MageClass::Storm];

    pub fn name(self) -> &'static str {
        match self {
            MageClass::Amber => "AMBER MAGE",
            MageClass::Frost => "FROST MAGE",
            MageClass::Storm => "STORM MAGE",
        }
    }

    pub fn palette(self) -> (u32, u32, u32, u32, u32) {
        match self {
            MageClass::Amber => (0xFFB042, 0xE86318, 0x9C2F10, 0x4E214F, 0x7CF3FF),
            MageClass::Frost => (0x9DEFFF, 0x2994B8, 0x16536E, 0x1D2E4A, 0xFFFFFF),
            MageClass::Storm => (0xD6A4FF, 0x703BB8, 0x3D1C6E, 0xE6B83A, 0x6EF7FF),
        }
    }

    pub fn accent(self) -> u32 {
        self.palette().0
    }
}

/// Persistent Metroidvania world save (serialized to localStorage / ambermage_mv_save.txt).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaSave {
    pub has_save: bool,
    pub shrine_room: u32,
    pub visited_mask: u32,
    pub taken_rooms_mask: u32,
    pub gates_open: u8,
    pub seals: u8,
    pub bosses_defeated: u8,
    pub items_mask: u32,
    pub gold: u32,
    pub deaths: u32,
    pub wins: u32,
    pub run_ticks: u32,
    pub biomes_discovered: u8,
}

impl MetaSave {
    pub fn encode(&self) -> String {
        format!(
            "mv1,{},{},{},{},{},{},{},{},{},{},{},{}",
            if self.has_save { 1 } else { 0 },
            self.shrine_room,
            self.visited_mask,
            self.taken_rooms_mask,
            self.gates_open,
            self.seals,
            self.bosses_defeated,
            self.items_mask,
            self.gold,
            self.deaths,
            self.wins,
            self.run_ticks,
        ) + &format!(",{}", self.biomes_discovered)
    }

    pub fn decode(s: &str) -> Self {
        let p: Vec<&str> = s.trim().split(',').collect();
        if (p.len() != 13 && p.len() != 14) || p[0] != "mv1" {
            return Self::default();
        }
        Self {
            has_save: p[1] == "1",
            shrine_room: p[2].parse().unwrap_or(0),
            visited_mask: p[3].parse().unwrap_or(1),
            taken_rooms_mask: p[4].parse().unwrap_or(0),
            gates_open: p[5].parse().unwrap_or(0),
            seals: p[6].parse().unwrap_or(0),
            bosses_defeated: p[7].parse().unwrap_or(0),
            items_mask: p[8].parse().unwrap_or(0),
            gold: p[9].parse().unwrap_or(0),
            deaths: p[10].parse().unwrap_or(0),
            wins: p[11].parse().unwrap_or(0),
            run_ticks: p[12].parse().unwrap_or(0),
            biomes_discovered: p.get(13).and_then(|v| v.parse().ok()).unwrap_or(0),
        }
    }

    pub fn seals_count(&self) -> u32 {
        (self.seals & 0b111).count_ones()
    }

    pub fn items_count(&self) -> u32 {
        self.items_mask.count_ones()
    }

    pub fn completion_pct(&self, total_rooms: usize) -> u32 {
        let vis = self.visited_mask.count_ones() as f32 / total_rooms.max(1) as f32;
        let sls = self.seals_count() as f32 / 3.0;
        let bos = (self.bosses_defeated & 0b11111).count_ones() as f32 / 5.0;
        let itm = self.items_count() as f32 / 7.0;
        ((vis * 35.0 + sls * 25.0 + bos * 20.0 + itm * 20.0).min(100.0)).round() as u32
    }

    pub fn mark_item(&mut self, item: ItemId) {
        if let Some(idx) = ItemId::ALL.iter().position(|&x| x == item) {
            self.items_mask |= 1u32 << idx;
        }
    }

    pub fn items_vec(&self) -> Vec<ItemId> {
        ItemId::ALL
            .iter()
            .enumerate()
            .filter_map(|(i, &it)| if (self.items_mask & (1u32 << i)) != 0 { Some(it) } else { None })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Transition {
    pub dx: i32,
    pub dy: i32,
    pub frame: u8,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
    pub mage_class: MageClass,
    pub tick: u32,
    pub run_ticks: u32,
    pub rooms: Vec<WorldRoom>,
    pub cur_room: usize,
    pub shrine_room: usize,
    pub gates_open: u8,
    pub seals: u8,
    pub bosses_defeated: u8,
    pub px: f32,
    pub py: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing_right: bool,
    pub on_ground: bool,
    pub coyote: u8,
    pub jump_buf: u8,
    pub air_jumps_left: u8,
    pub dash_timer: u8,
    pub dash_cd: u8,
    pub fire_cd: u8,
    pub cast_anim: u8,
    pub charge_ticks: u16,
    pub hurt_timer: u8,
    pub hp: i32,
    pub soul_hp: i32,
    pub spell_charges: u8,
    pub gold: u32,
    pub deaths: u32,
    pub items: Vec<ItemId>,
    pub synergies: Vec<Synergy>,
    pub stats: Stats,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub dmg_pops: Vec<DamagePop>,
    pub arcs: Vec<LightningArc>,
    pub afterimages: Vec<(f32, f32, bool, u8)>,
    pub shockwaves: Vec<(f32, f32, u8, u32)>,
    pub muzzle_flash: u8,
    pub banner: Option<(String, String, u32, u16)>,
    pub biome_card: Option<(u32, u16)>,
    pub biomes_discovered: u8,
    pub room_toast: u16,
    pub boss_intro: u8,
    pub boss_dps_bucket: f32,
    pub chrono_slow: u8,
    pub hitstop: u8,
    pub shake: u8,
    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_up: bool,
    pub prev_down: bool,
    pub prev_dash: bool,
    pub prev_spell: bool,
    pub prev_start: bool,
    pub prev_map: bool,
    pub title_cursor: u8,
    pub show_controls: bool,
    pub pause_cursor: u8,
    pub room_grace: u8,
}

pub struct AmberGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
    pub meta: MetaSave,
    pub meta_dirty: bool,
    pub should_quit: bool,
    pub show_debug: bool,
    pub fb: Vec<u32>,
    rewind: VecDeque<WorldState>,
    prev_room_fb: Vec<u32>,
    cur_room_fb: Vec<u32>,
    transition: Option<Transition>,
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
            rewind: VecDeque::with_capacity(REWIND_CAP),
            prev_room_fb: vec![0; SCREEN_W * SCREEN_H],
            cur_room_fb: vec![0; SCREEN_W * SCREEN_H],
            transition: None,
        };
        g.enter_room(0, 240.0, 240.0, None);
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

    /// Starts a fresh Metroidvania adventure (or continues saved progress when `resume` is true).
    pub fn restart(&mut self, _seed: u64, start_playing: bool) {
        self.world = Self::init_world(if start_playing { Mode::Playing } else { Mode::Title });
        self.rewind.clear();
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(0, 240.0, 240.0, None);
        // Trigger Dusk Citadel discovery card cleanly on a fresh New Game!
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
        w.gates_open = self.meta.gates_open;
        w.seals = self.meta.seals;
        w.bosses_defeated = self.meta.bosses_defeated;
        w.gold = self.meta.gold;
        w.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.biomes_discovered = self.meta.biomes_discovered;
        w.items = self.meta.items_vec();
        w.stats = Stats::from_items(&w.items);
        w.synergies = Synergy::detect_all(&w.items);
        w.hp = w.stats.max_hp;
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
            if (self.meta.taken_rooms_mask & (1u32 << i)) != 0 {
                for p in &mut r.pedestals {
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
        self.world = w;
        self.rewind.clear();
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(spawn_room, 240.0, 240.0, None);
        self.world.banner = Some((
            "PROGRESS RESTORED".into(),
            format!("SEALS {}/3  ·  RELICS {}", self.world.seals_count(), self.world.items.len()),
            0x7CF3FF,
            120,
        ));
    }

    fn sync_save(&mut self) {
        self.meta.has_save = true;
        self.meta.shrine_room = self.world.shrine_room as u32;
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
            if r.visited {
                vis |= 1u32 << i;
            }
            if !r.pedestals.is_empty() && r.pedestals.iter().all(|p| p.taken) {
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

    pub fn rewind_frame(&mut self) -> bool {
        self.transition = None;
        if let Some(prev) = self.rewind.pop_back() {
            self.world = prev;
            true
        } else {
            false
        }
    }

    fn init_world(mode: Mode) -> WorldState {
        let rooms = build_world();
        let stats = Stats::from_items(&[]);
        WorldState {
            mode,
            mage_class: MageClass::Amber,
            tick: 0,
            run_ticks: 0,
            rooms,
            cur_room: 0,
            shrine_room: 0,
            gates_open: 0,
            seals: 0,
            bosses_defeated: 0,
            px: 240.0,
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
            cast_anim: 0,
            charge_ticks: 0,
            hurt_timer: 0,
            hp: stats.max_hp,
            soul_hp: 0,
            spell_charges: 1,
            gold: 0,
            deaths: 0,
            items: Vec::new(),
            synergies: Vec::new(),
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
            prev_start: false,
            prev_map: false,
            title_cursor: 0,
            show_controls: false,
            pause_cursor: 0,
            room_grace: 0,
        }
    }

    fn is_gate_unlocked(&self, kind: GateKind, flag_id: u8) -> bool {
        if kind == GateKind::ThreeSeals {
            return (self.world.seals & 0b111) == 0b111;
        }
        (self.world.gates_open & (1u8 << flag_id)) != 0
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
        self.world.room_grace = 16;
        self.world.room_toast = 110;
        self.world.boss_dps_bucket = 0.0;

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        let cur_biome = room.biome;
        // First time entering each biome triggers a stylized Hollow Knight-style Discovery Card!
        let b_bit = 1u8 << ((cur_biome.saturating_sub(1)) % 5);
        let newly_discovered =
            self.world.mode == Mode::Playing && (self.world.biomes_discovered & b_bit) == 0;
        if newly_discovered {
            self.world.biomes_discovered |= b_bit;
            self.world.biome_card = Some((cur_biome, 180));
            self.world.room_toast = 0;
            self.audio.trigger(Sfx::ItemGet);
        }
        // Respawn regular enemies on revisit (classic Metroidvania feel!), but NEVER respawn defeated bosses!
        let is_boss_room = room.kind == RoomKind::Boss;
        let boss_done = room
            .boss_id
            .map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0)
            .unwrap_or(false);
        if is_boss_room && !boss_done {
            room.cleared = false;
            self.world.boss_intro = 68;
        } else if !is_boss_room && !room.spawns.is_empty() {
            room.cleared = false;
        }

        // Balanced Metroidvania progression: fair opening in Dusk Citadel, steeper late-game biomes!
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
                    EnemyKind::IronSentinel => (56.0, true),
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
                    vx: if matches!(sp.kind, EnemyKind::PyroArchon | EnemyKind::SolarSovereign) {
                        0.7
                    } else {
                        0.0
                    },
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    timer: (ei as u16 * 30) % 75,
                    spawn_in: 24,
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

        let new_syns = Synergy::detect_all(&self.world.items);
        let unlocked = new_syns.iter().copied().find(|s| !self.world.synergies.contains(s));
        self.world.synergies = new_syns;

        let hint = match item {
            ItemId::WindBoots => "DOUBLE JUMP UNLOCKED!",
            ItemId::FrostPrism => "SHATTERS BLUE FROST GATES",
            ItemId::ChainSpark => "POWERS GOLD SPARK GATES",
            ItemId::SunfireCore => "HOLD CAST: SHATTERS SOLAR GATES",
            _ => item.desc(),
        };

        if let Some(syn) = unlocked {
            self.world.banner = Some((format!("SYNERGY: {}", syn.name()), syn.desc().into(), syn.color(), 180));
            self.audio.trigger(Sfx::BossWin);
        } else {
            self.world.banner = Some((item.name().into(), hint.into(), item.color(), 180));
            self.audio.trigger(Sfx::BossWin);
        }
        self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 20);
        self.sync_save();
    }

    pub fn has_synergy(&self, s: Synergy) -> bool {
        self.world.synergies.contains(&s)
    }

    fn cast_active_spell(&mut self) {
        if self.world.spell_charges == 0 {
            return;
        }
        self.world.spell_charges -= 1;
        self.world.chrono_slow = self.world.chrono_slow.max(90);
        self.world.shake = 8;
        self.world.hitstop = 3;

        let px = self.world.px;
        let py = self.world.py - 12.0;
        let mut cleared_pts = Vec::new();
        self.world.projectiles.retain(|p| {
            if p.friendly {
                return true;
            }
            let d2 = (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py);
            if d2 <= 120.0 * 120.0 {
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
                sawblade: false,
                frost: self.world.stats.frost_level > 0,
                spark: self.world.stats.chain_level > 0,
                cluster: 0,
                homing: 0,
                charged: self.world.stats.sunfire_level > 0,
                life: 38,
                hit_ids: Vec::new(),
            });
        }
        self.spawn_burst(px, py, 0xFFD23F, 22);
        self.audio.trigger(Sfx::ActiveSpell);
    }

    pub fn step_frame(&mut self, input: InputState, dash_pressed: bool, spell_pressed: bool) -> Vec<i16> {
        let biome = self.world.rooms[self.world.cur_room].biome;
        if let Some(ref mut tr) = self.transition {
            tr.frame += 1;
            if tr.frame >= TRANS_FRAMES {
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
        let up_edge = up_now && !self.world.prev_up;
        let down_edge = down_now && !self.world.prev_down;
        let dash_edge = dash_pressed && !self.world.prev_dash;
        let spell_edge = spell_pressed && !self.world.prev_spell;
        let start_edge = start_now && !self.world.prev_start;
        let map_edge = map_now && !self.world.prev_map;

        self.world.prev_a = a_now;
        self.world.prev_b = b_now;
        self.world.prev_up = up_now;
        self.world.prev_down = down_now;
        self.world.prev_dash = dash_pressed;
        self.world.prev_spell = spell_pressed;
        self.world.prev_start = start_now;
        self.world.prev_map = map_now;

        if self.world.boss_intro > 0 && self.world.mode == Mode::Playing {
            self.world.boss_intro -= 1;
            self.world.tick = self.world.tick.wrapping_add(1);
            return self.audio.step_frame_stereo_floor(true, true, biome);
        }

        let in_boss = self.world.rooms[self.world.cur_room].kind == RoomKind::Boss
            && !self.world.rooms[self.world.cur_room].cleared;

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.show_controls {
                    if a_edge || start_edge || map_edge || up_edge || down_edge {
                        self.world.show_controls = false;
                        self.audio.trigger(Sfx::Pickup);
                    }
                    return self.audio.step_frame_stereo_floor(false, false, biome);
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.title_cursor >= item_count {
                    self.world.title_cursor = 0;
                }
                if up_edge {
                    self.world.title_cursor = (self.world.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::Pickup);
                } else if down_edge {
                    self.world.title_cursor = (self.world.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::Pickup);
                } else if a_edge || start_edge {
                    let choice = if self.meta.has_save {
                        self.world.title_cursor
                    } else {
                        self.world.title_cursor + 1
                    };
                    match choice {
                        0 => {
                            self.continue_from_save();
                            self.audio.trigger(Sfx::Pickup);
                        }
                        1 => {
                            self.meta = MetaSave::default();
                            self.meta_dirty = true;
                            self.restart(0, true);
                            self.sync_save();
                            self.audio.trigger(Sfx::Pickup);
                        }
                        2 => {
                            self.world.show_controls = true;
                            self.audio.trigger(Sfx::Pickup);
                        }
                        _ => {
                            self.should_quit = true;
                            self.audio.trigger(Sfx::Deflect);
                        }
                    }
                }
                return self.audio.step_frame_stereo_floor(false, false, biome);
            }
            Mode::PauseMenu => {
                self.world.tick = self.world.tick.wrapping_add(1);
                const MENU_N: u8 = 6;
                if map_edge {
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
                            self.world.mode = Mode::Playing;
                            self.world.hp = self.world.stats.max_hp;
                            self.world.spell_charges = self.world.spell_charges.max(1);
                            self.enter_room(shrine, 240.0, 240.0, None);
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
                } else if start_edge || a_edge {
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
                } else if start_edge {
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
                    self.world.mode = Mode::Playing;
                    self.world.hp = self.world.stats.max_hp;
                    self.world.spell_charges = self.world.spell_charges.max(1);
                    self.world.hurt_timer = 45;
                    self.enter_room(shrine, 240.0, 240.0, None);
                    self.world.banner = Some((
                        "RESPAWNED AT SHRINE".into(),
                        "PROGRESS PRESERVED".into(),
                        0x7CF3FF,
                        95,
                    ));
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
                    self.enter_room(0, 240.0, 240.0, None);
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

        if self.rewind.len() >= REWIND_CAP {
            self.rewind.pop_front();
        }
        self.rewind.push_back(self.world.clone());

        self.world.tick = self.world.tick.wrapping_add(1);
        self.world.run_ticks = self.world.run_ticks.wrapping_add(1);
        self.world.room_grace = self.world.room_grace.saturating_sub(1);
        self.world.room_toast = self.world.room_toast.saturating_sub(1);
        self.world.boss_dps_bucket =
            (self.world.boss_dps_bucket - 0.14 - biome as f32 * 0.04).max(0.0);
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
        if !a_now && self.world.vy < -2.6 {
            self.world.vy *= 0.80;
        }
        if self.world.dash_timer == 0 {
            self.world.vy = (self.world.vy + GRAVITY).min(MAX_FALL);
        }

        // Auto-fire + auto-charge Sunfire Core!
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
        // Crisp landing dust puffs & soft muffled stone thud!
        if !was_on_ground && self.world.on_ground && fall_vel > 2.2 {
            self.spawn_dust(self.world.px, self.world.py, 0.0, 5);
            self.audio.trigger(Sfx::Land);
        }
        self.update_camera();

        // Normal rooms ALWAYS stay open so you can dash past or retreat! Only Boss arenas & elemental gates lock!
        if !self.room_boss_locked() && self.world.room_grace == 0 {
            self.check_doors(down_now);
        }

        // Save Shrine interaction (UP: full heal + checkpoint + persist!)
        if let Some((sx, sy)) = self.world.rooms[self.world.cur_room].shrine {
            if up_edge && (self.world.px - sx).abs() < 24.0 && (self.world.py - sy).abs() < 32.0 {
                self.world.shrine_room = self.world.cur_room;
                self.world.hp = self.world.stats.max_hp;
                self.world.soul_hp = self.world.soul_hp.max(1);
                self.world.spell_charges = self.world.spell_charges.max(2);
                self.sync_save();
                self.world.banner = Some((
                    "SHRINE ACTIVATED".into(),
                    "HP RESTORED  ·  GAME SAVED".into(),
                    0x57E37A,
                    110,
                ));
                self.spawn_burst(sx, sy - 16.0, 0x57E37A, 18);
                self.audio.trigger(Sfx::ItemGet);
            }
        }

        // Pedestals require pressing UP to confirm!
        let mut claimed = None;
        for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter().enumerate() {
            if !p.taken && up_edge && (self.world.px - p.x).abs() < 22.0 && (self.world.py - p.y).abs() < 32.0 {
                claimed = Some((i, p.kind));
                break;
            }
        }
        if let Some((idx, kind)) = claimed {
            self.world.rooms[self.world.cur_room].pedestals[idx].taken = true;
            match kind {
                PedestalKind::Relic(it) | PedestalKind::AltarDeal(it) => self.grant_item(it),
                PedestalKind::HeartPotion => {
                    self.world.hp = self.world.stats.max_hp;
                    self.sync_save();
                }
                PedestalKind::SoulOrb => {
                    self.world.soul_hp = (self.world.soul_hp + 2).min(6);
                    self.sync_save();
                }
            }
        }

        // Breakable urns
        if self.world.dash_timer > 0 {
            let cur = self.world.cur_room;
            let mut broke = Vec::new();
            for u in &mut self.world.rooms[cur].urns {
                if !u.broken && (self.world.px - u.x).abs() < 16.0 && (self.world.py - u.y).abs() < 24.0 {
                    u.broken = true;
                    broke.push((u.x, u.y));
                }
            }
            for (ux, uy) in broke {
                self.on_urn_broken(ux, uy);
            }
        }

        self.update_shield_orbs();
        self.update_enemies(hw, h);
        self.update_projectiles();
        self.update_pickups();
        self.update_particles();
        self.world.arcs.retain_mut(|a| if a.life > 1 { a.life -= 1; true } else { false });
        self.world.dmg_pops.retain_mut(|d| {
            d.y -= 0.45;
            if d.life > 1 { d.life -= 1; true } else { false }
        });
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
                    if let Some(sb) = seal_opt {
                        self.world.seals |= 1u8 << sb;
                    }
                    self.grant_item(ItemId::VitalChalice);
                    if let Some(boon) = boon_opt {
                        self.grant_item(boon);
                    }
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

    fn fire_volley(&mut self, left: bool, right: bool, up: bool, down: bool, charged: bool) {
        let s = self.world.stats.clone();
        self.world.fire_cd = if charged { 10 } else { s.fire_cooldown.max(8) };
        self.world.cast_anim = 7;
        self.world.muzzle_flash = if charged { 4 } else { 2 };

        let mut ax: f32 = if right { 1.0 } else if left { -1.0 } else if self.world.facing_right { 1.0 } else { -1.0 };
        let mut ay: f32 = 0.0;
        if up && !left && !right {
            ax = 0.0;
            ay = -1.0;
        } else if down && !self.world.on_ground && !left && !right {
            ax = 0.0;
            ay = 1.0;
        }
        let len = (ax * ax + ay * ay).sqrt().max(1.0);
        let base_ang = (ay / len).atan2(ax / len);

        let count = 1 + s.extra_shots as usize;
        let spread = 0.17;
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
        let size = (s.shot_size + if charged { 6 } else { 0 }).min(16);
        let spd = s.shot_speed + if charged { 1.4 } else { 0.0 };
        let col = if charged {
            0xFFF09A
        } else if s.frost_level > 0 {
            0x6CE4FF
        } else if s.chain_level > 0 {
            0xFFD23F
        } else {
            0xFFB042
        };

        for i in 0..count {
            let off = (i as f32 - (count as f32 - 1.0) * 0.5) * spread;
            let ang = base_ang + off;
            self.world.projectiles.push(Projectile {
                x: self.world.px + ang.cos() * 11.0,
                y: self.world.py - 14.0 + ang.sin() * 6.0,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                damage: dmg,
                size,
                color: col,
                friendly: true,
                bounces: s.bounces,
                pierce: s.pierce + if charged { 3 } else { 0 },
                sawblade: s.sawblade,
                frost: s.frost_level > 0,
                spark: s.chain_level > 0,
                cluster: s.cluster_level,
                homing: s.homing_level,
                charged,
                life: 78,
                hit_ids: Vec::new(),
            });
        }
        self.audio.trigger(if charged { Sfx::ChargeRelease } else { Sfx::Cast });
    }

    /// Only Boss arenas seal doors during combat — normal rooms let you move freely like a classic Metroidvania!
    fn room_boss_locked(&self) -> bool {
        let r = &self.world.rooms[self.world.cur_room];
        r.kind == RoomKind::Boss && !r.cleared
    }

    fn side_locked_gate(&self, side: DoorSide) -> Option<(GateKind, u8)> {
        let room = &self.world.rooms[self.world.cur_room];
        for g in &room.gates {
            if g.side == side && !self.is_gate_unlocked(g.kind, g.flag_id) {
                return Some((g.kind, g.flag_id));
            }
        }
        None
    }

    fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let room = &self.world.rooms[self.world.cur_room];
        let rw = room.w as i32;
        let rh = room.h as i32;
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh {
            return RoomTile::Solid;
        }
        let boss_lock = self.room_boss_locked();
        let blocked_l = boss_lock || self.side_locked_gate(DoorSide::Left).is_some();
        let blocked_r = boss_lock || self.side_locked_gate(DoorSide::Right).is_some();
        let blocked_u = boss_lock || self.side_locked_gate(DoorSide::Up).is_some();
        let blocked_d = boss_lock || self.side_locked_gate(DoorSide::Down).is_some();
        let lr = room.door_l_row as i32;
        let rr = room.door_r_row as i32;
        let uc = room.door_u_col as i32;
        let dc = room.door_d_col as i32;
        if tx == 0 && ty >= lr && ty <= lr + 3 && room.door_l && blocked_l { return RoomTile::Solid; }
        if tx == rw - 1 && ty >= rr && ty <= rr + 3 && room.door_r && blocked_r { return RoomTile::Solid; }
        if ty <= 1 && tx >= uc && tx <= uc + 3 && room.door_u && blocked_u { return RoomTile::Solid; }
        if ty >= rh - 2 && tx >= dc && tx <= dc + 3 && room.door_d && blocked_d { return RoomTile::Solid; }
        room.tiles[ty as usize * room.w + tx as usize]
    }

    fn resolve_x(&mut self, hw: f32, h: f32) {
        let min_ty = ((self.world.py - h + 2.0) / TILE as f32).floor() as i32;
        let max_ty = ((self.world.py - 2.0) / TILE as f32).floor() as i32;
        let room = &self.world.rooms[self.world.cur_room];
        let rw = room.w as i32;
        let boss_lock = self.room_boss_locked();
        let open_r = !boss_lock && self.side_locked_gate(DoorSide::Right).is_none();
        let open_l = !boss_lock && self.side_locked_gate(DoorSide::Left).is_none();
        if self.world.vx > 0.0 {
            let tx = ((self.world.px + hw) / TILE as f32).floor() as i32;
            if tx >= rw && open_r && room.door_r { return; }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid {
                    self.world.px = tx as f32 * TILE as f32 - hw;
                    self.world.vx = 0.0;
                    break;
                }
            }
        } else if self.world.vx < 0.0 {
            let tx = ((self.world.px - hw) / TILE as f32).floor() as i32;
            if tx < 0 && open_l && room.door_l { return; }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid {
                    self.world.px = (tx + 1) as f32 * TILE as f32 + hw;
                    self.world.vx = 0.0;
                    break;
                }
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
                if t == RoomTile::Spike && self.world.dash_timer == 0 {
                    self.hurt_player();
                }
                let is_exit_grate = down_open && has_door_d && ty == floor_ty && tx >= d_col && tx <= d_col + 3;
                let allow_drop = (drop_through && is_exit_grate) || (drop_through && t == RoomTile::Platform && ty != floor_ty);
                if t == RoomTile::Solid
                    || (t == RoomTile::Platform && !allow_drop && prev_y <= ty as f32 * TILE as f32 + 4.0)
                {
                    self.world.py = ty as f32 * TILE as f32;
                    self.world.vy = 0.0;
                    self.world.on_ground = true;
                    break;
                }
            }
        } else {
            let ty = ((self.world.py - h) / TILE as f32).floor() as i32;
            for tx in min_tx..=max_tx {
                if self.tile_at(tx, ty) == RoomTile::Solid {
                    self.world.py = (ty + 1) as f32 * TILE as f32 + h;
                    self.world.vy = 0.0;
                    break;
                }
            }
        }
    }

    fn on_urn_broken(&mut self, ux: f32, uy: f32) {
        self.audio.trigger(Sfx::Hit);
        self.spawn_burst(ux, uy - 8.0, 0xC97A50, 8);
        let roll = ((ux as u32).wrapping_mul(31) + self.world.tick) % 100;
        if roll < 50 {
            self.world.pickups.push(Pickup {
                kind: PickupKind::Coin,
                x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600,
            });
        } else if roll < 72 {
            self.world.pickups.push(Pickup {
                kind: PickupKind::Heart,
                x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600,
            });
        }
    }

    fn door_dest_kind(&self, dx: i32, dy: i32) -> RoomKind {
        let cur = &self.world.rooms[self.world.cur_room];
        self.world
            .rooms
            .iter()
            .find(|r| r.gx == cur.gx + dx && r.gy == cur.gy + dy)
            .map(|r| r.kind)
            .unwrap_or(RoomKind::Combat)
    }

    fn check_doors(&mut self, down_held: bool) {
        let cur = self.world.cur_room;
        let r = &self.world.rooms[cur];
        let (gx, gy) = (r.gx, r.gy);
        let room_px_w = (r.w as i32 * TILE) as f32;
        let room_px_h = (r.h as i32 * TILE) as f32;
        let in_u_x = self.world.px >= r.door_u_col as f32 * 16.0 - 4.0
            && self.world.px <= (r.door_u_col as f32 + 4.0) * 16.0 + 4.0;
        let in_d_x = self.world.px >= r.door_d_col as f32 * 16.0 - 4.0
            && self.world.px <= (r.door_d_col as f32 + 4.0) * 16.0 + 4.0;
        let floor_y = room_px_h - 32.0;

        let dir = if self.world.px < 4.0 && r.door_l && self.side_locked_gate(DoorSide::Left).is_none() {
            Some((gx - 1, gy, (-1, 0)))
        } else if self.world.px > room_px_w - 4.0 && r.door_r && self.side_locked_gate(DoorSide::Right).is_none() {
            Some((gx + 1, gy, (1, 0)))
        } else if self.world.py < 24.0 && r.door_u && in_u_x && self.side_locked_gate(DoorSide::Up).is_none() {
            Some((gx, gy - 1, (0, -1)))
        } else if r.door_d
            && in_d_x
            && self.side_locked_gate(DoorSide::Down).is_none()
            && (self.world.py > floor_y + 6.0 || (down_held && self.world.py >= floor_y - 2.0))
        {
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
        let radius = 26.0f32;
        let base_ang = self.world.tick as f32 * 0.09;
        let mut hit_enemies = Vec::new();
        for i in 0..n {
            let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
            let ox = self.world.px + ang.cos() * radius;
            let oy = self.world.py - 12.0 + ang.sin() * radius;
            self.world.projectiles.retain(|p| {
                p.friendly || ((p.x - ox).abs() > 8.0 || (p.y - oy).abs() > 8.0)
            });
            if self.world.tick % 18 == 0 {
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if e.alive && e.spawn_in == 0 && (e.x - ox).abs() < 14.0 && ((e.y - 10.0) - oy).abs() < 14.0 {
                        hit_enemies.push(ei);
                    }
                }
            }
        }
        for ei in hit_enemies {
            self.damage_enemy(ei, 1, false);
        }
    }

    fn update_enemies(&mut self, hw: f32, h: f32) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.45 } else { 1.0 };
        let r_ref = &self.world.rooms[self.world.cur_room];
        let biome = r_ref.biome;
        let rw = r_ref.w as i32;
        let rh = r_ref.h as i32;
        let tiles_ref = &r_ref.tiles;
        let is_support = |x: f32, y: f32| -> bool {
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            if tx < 0 || tx >= rw || ty < 0 || ty >= rh {
                return true;
            }
            matches!(tiles_ref[ty as usize * rw as usize + tx as usize], RoomTile::Solid | RoomTile::Platform)
        };
        let is_wall = |x: f32, y: f32| -> bool {
            let tx = (x / 16.0).floor() as i32;
            let ty = (y / 16.0).floor() as i32;
            if tx < 0 || tx >= rw || ty < 0 || ty >= rh {
                return true;
            }
            tiles_ref[ty as usize * rw as usize + tx as usize] == RoomTile::Solid
        };
        let room_px_w = (rw * TILE) as f32;
        let floor_y = (rh - 2) as f32 * 16.0;
        let cam_mid_x = self.world.cam_x + SCREEN_W as f32 * 0.5;
        let cam_mid_y = self.world.cam_y + SCREEN_H as f32 * 0.5;
        let b_spd_base = (1.95 + (biome as f32 - 1.0) * 0.34).min(3.9);
        let px = self.world.px;
        let py = self.world.py;
        let mut shots = Vec::new();
        let mut hurt_dmg = 0;

        for e in &mut self.world.enemies {
            if !e.alive { continue; }
            if e.spawn_in > 0 { e.spawn_in -= 1; continue; }
            // Keep off-screen enemies in scrolling rooms asleep so you never take blind sniper hits!
            if (e.x - cam_mid_x).abs() > 300.0 || (e.y - cam_mid_y).abs() > 210.0 {
                continue;
            }
            if e.hurt_flash > 0 { e.hurt_flash -= 1; }
            if e.chill > 0 { e.chill -= 1; }
            let is_boss = matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign);
            let elite_spd = if e.is_elite { 1.22 } else { 1.0 };
            let enrage = is_boss && e.hp <= e.max_hp / 2;
            let raw_slow: f32 = slow_mult * if e.chill > 0 { 0.55 } else { 1.0 };
            let eff_slow = if is_boss { raw_slow.max(0.68) } else { raw_slow };
            let spd = eff_slow * elite_spd * if enrage { 1.32 } else { 1.0 };
            e.telegraph = false;

            match e.kind {
                EnemyKind::HardHat => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    let cycle = e.timer % 140;
                    e.shielded = cycle < 46;
                    e.telegraph = (62..88).contains(&cycle);
                    // Gravity & ground landing so HardHat can NEVER float in midair!
                    let grounded = is_support(e.x, e.y + 1.0);
                    if !grounded {
                        e.vy = (e.vy + 0.28 * spd).min(5.5);
                        let prev_y = e.y;
                        e.y += e.vy * spd;
                        let new_ty = (e.y / 16.0).floor() as i32;
                        if is_support(e.x, e.y) && prev_y <= new_ty as f32 * 16.0 + 4.0 {
                            e.y = new_ty as f32 * 16.0;
                            e.vy = 0.0;
                        } else if e.y >= floor_y {
                            e.y = floor_y;
                            e.vy = 0.0;
                        }
                    } else if !e.shielded {
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        let next_x = (e.x + dir * 0.55 * spd).clamp(32.0, room_px_w - 32.0);
                        // Stop cleanly at platform ledges & walls instead of walking off into air!
                        if is_support(next_x + dir * 8.0, e.y + 2.0) && !is_wall(next_x + dir * 9.0, e.y - 8.0) {
                            e.x = next_x;
                        }
                        if cycle == 88 {
                            for dy in [-0.25f32, 0.0, 0.25] {
                                shots.push(Projectile {
                                    x: e.x + dir * 8.0, y: e.y - 9.0,
                                    vx: dir * b_spd_base, vy: dy * b_spd_base,
                                    damage: 1, size: 5, color: 0xFF3377, friendly: false,
                                    bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                                    cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
                EnemyKind::Gargoyle => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    e.telegraph = (72..102).contains(&e.timer);
                    if e.timer >= 102 {
                        e.timer = 0;
                        let dx = px - e.x;
                        let dy = (py - 11.0) - (e.y - 12.0);
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        let s = b_spd_base * 1.15;
                        shots.push(Projectile {
                            x: e.x, y: e.y - 12.0,
                            vx: (dx / len) * s, vy: (dy / len) * s,
                            damage: 1, size: 5, color: 0xFF3377, friendly: false,
                            bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                            cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
                        });
                    }
                }
                EnemyKind::FlutterWisp => {
                    e.timer = e.timer.wrapping_add(1);
                    let dx = px - e.x;
                    let dy = (py - 20.0) - e.y;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    let pause = if (e.timer % 90) < 20 { 0.25 } else { 1.0 };
                    e.x += (dx / len) * 0.65 * spd * pause;
                    e.y += (dy / len) * 0.45 * spd * pause + (e.timer as f32 * 0.1).sin() * 0.35;
                }
                EnemyKind::HopSlime => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    if e.y >= floor_y - 0.1 {
                        let wait = e.timer % 68;
                        e.telegraph = (38..67).contains(&wait);
                        if wait >= 66 {
                            let dir = if px < e.x { -1.0 } else { 1.0 };
                            e.vx = dir * 1.42 * elite_spd;
                            e.vy = -4.6;
                        }
                    } else {
                        e.vy += 0.24 * spd;
                    }
                    e.x = (e.x + e.vx * spd).clamp(28.0, room_px_w - 28.0);
                    e.y += e.vy * spd;
                    if e.y >= floor_y {
                        e.y = floor_y;
                        e.vy = 0.0;
                        e.vx = 0.0;
                    }
                }
                EnemyKind::IronSentinel => {
                    e.timer = e.timer.wrapping_add(if enrage { 2 } else { 1 });
                    let dir = if px < e.x { -1.0 } else { 1.0 };
                    let period = if enrage { 112 } else { 128 };
                    let cyc = e.timer % period;
                    e.telegraph = (18..36).contains(&cyc) || (64..86).contains(&cyc);
                    e.vy += 0.28 * spd;
                    e.y += e.vy * spd;
                    e.x = (e.x + e.vx * spd).clamp(40.0, SCREEN_W as f32 - 40.0);
                    if e.y >= 15.0 * 16.0 {
                        e.y = 15.0 * 16.0;
                        e.vy = 0.0;
                        e.vx *= 0.85;
                    }
                    if cyc == 36 {
                        e.vy = -6.2;
                        e.vx = dir * if enrage { 2.8 } else { 2.2 };
                    } else if cyc == 86 {
                        let ang = ((py - 12.0) - (e.y - 22.0)).atan2(px - e.x);
                        let bs = (b_spd_base * 1.15).min(3.2);
                        let spread: &[f32] = if enrage { &[-0.42, -0.21, 0.0, 0.21, 0.42] } else { &[-0.26, 0.0, 0.26] };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x, y: e.y - 22.0,
                                vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                damage: 1, size: 6, color: 0xFF3377, friendly: false,
                                bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                                cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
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
                    e.x = 240.0 + e.vx.sin() * 145.0;
                    e.y = 104.0 + (e.vx * 2.0).sin() * 24.0;
                    if cyc == 0 {
                        let count = if enrage { 12 } else { 8 };
                        let base = e.vx * 1.7;
                        let bs = (b_spd_base * 1.1).min(3.1);
                        for k in 0..count {
                            let ang = base + (k as f32 / count as f32) * std::f32::consts::TAU;
                            shots.push(Projectile {
                                x: e.x, y: e.y,
                                vx: ang.cos() * bs, vy: ang.sin() * bs,
                                damage: 1, size: 5, color: 0xFF3377, friendly: false,
                                bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                                cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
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
                    e.x = 240.0 + e.vx.sin() * 140.0;
                    e.y = 104.0 + (e.vx * 1.5).sin() * 20.0;
                    if cyc == 0 {
                        let bs = (b_spd_base * 1.12).min(3.4);
                        if wave == 0 {
                            let ang = ((py - 12.0) - e.y).atan2(px - e.x);
                            let n = if enrage { 7 } else { 5 };
                            for i in 0..n {
                                let off = (i as f32 - (n as f32 - 1.0) * 0.5) * 0.22;
                                shots.push(Projectile {
                                    x: e.x, y: e.y,
                                    vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                    damage: 1, size: 6, color: 0xFFD23F, friendly: false,
                                    bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                                    cluster: 0, homing: 0, charged: false, life: 200, hit_ids: Vec::new(),
                                });
                            }
                        } else {
                            let count = if enrage { 14 } else { 10 };
                            let base = e.vx * 2.1;
                            for k in 0..count {
                                let ang = base + (k as f32 / count as f32) * std::f32::consts::TAU;
                                shots.push(Projectile {
                                    x: e.x, y: e.y,
                                    vx: ang.cos() * (bs * 0.92), vy: ang.sin() * (bs * 0.92),
                                    damage: 1, size: 5, color: 0xFF7B29, friendly: false,
                                    bounces: 0, pierce: 0, sawblade: false, frost: false, spark: false,
                                    cluster: 0, homing: 0, charged: false, life: 200, hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
            }

            let (ehw, eh) = match e.kind {
                EnemyKind::IronSentinel => (18.0, 40.0),
                EnemyKind::PyroArchon => (18.0, 32.0),
                EnemyKind::SolarSovereign => (20.0, 38.0),
                _ => (9.0, 16.0),
            };
            let ey_mid = if matches!(e.kind, EnemyKind::FlutterWisp | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { e.y } else { e.y - eh * 0.5 };
            if self.world.dash_timer == 0
                && (px - e.x).abs() < hw + ehw - 2.0
                && ((py - h * 0.5) - ey_mid).abs() < h * 0.5 + eh * 0.5 - 2.0
            {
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
        let side = if tx <= 0 && ty >= lr && ty <= lr + 3 {
            DoorSide::Left
        } else if tx >= rw - 1 && ty >= rr && ty <= rr + 3 {
            DoorSide::Right
        } else if ty <= 1 && tx >= uc && tx <= uc + 3 {
            DoorSide::Up
        } else if ty >= rh - 2 && tx >= dc && tx <= dc + 3 {
            DoorSide::Down
        } else {
            return false;
        };

        let Some((kind, flag_id)) = self.side_locked_gate(side) else {
            return false;
        };
        if kind == GateKind::ThreeSeals {
            self.audio.trigger(Sfx::Deflect);
            self.world.dmg_pops.push(DamagePop {
                x: pr.x.clamp(48.0, 432.0),
                y: pr.y.clamp(32.0, 224.0),
                text: format!("{}/3 SEALS", self.world.seals_count()),
                color: 0xFFF2A6,
                life: 40,
            });
            return true;
        }
        let matches_elem = match kind {
            GateKind::Frost => pr.frost,
            GateKind::Spark => pr.spark,
            GateKind::Solar => pr.charged,
            GateKind::ThreeSeals => false,
        };
        if matches_elem {
            self.world.gates_open |= 1u8 << flag_id;
            self.sync_save();
            self.world.shake = 7;
            self.audio.trigger(Sfx::BossWin);
            self.spawn_burst(pr.x, pr.y, kind.color(), 20);
            self.world.banner = Some((
                format!("{} GATE OPENED!", kind.label()),
                "SHORTCUT PERMANENTLY UNLOCKED".into(),
                kind.color(),
                120,
            ));
        } else {
            self.audio.trigger(Sfx::Deflect);
            self.world.dmg_pops.push(DamagePop {
                x: pr.x.clamp(56.0, 424.0),
                y: pr.y.clamp(32.0, 224.0),
                text: kind.hint().into(),
                color: kind.color(),
                life: 42,
            });
        }
        true
    }

    fn update_projectiles(&mut self) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.42 } else { 1.0 };
        let mut alive = Vec::with_capacity(self.world.projectiles.len());
        let mut hits: Vec<(usize, i32, bool)> = Vec::new();
        let mut deflected = false;
        let mut hurt = false;
        let mut broken_urns = Vec::new();
        let mut deflect_pops = Vec::new();

        let projs = std::mem::take(&mut self.world.projectiles);
        for mut pr in projs {
            if pr.life == 0 { continue; }
            pr.life -= 1;

            let step = if pr.friendly { 1.0 } else { slow_mult };
            let nx = pr.x + pr.vx * step;
            let ny = pr.y + pr.vy * step;
            let tx_new = (nx / TILE as f32).floor() as i32;
            let ty_cur = (pr.y / TILE as f32).floor() as i32;
            let tx_cur = (pr.x / TILE as f32).floor() as i32;
            let ty_new = (ny / TILE as f32).floor() as i32;

            let hit_x = self.tile_at(tx_new, ty_cur) == RoomTile::Solid;
            let hit_y = self.tile_at(tx_cur, ty_new) == RoomTile::Solid;
            if hit_x || hit_y {
                if pr.friendly {
                    let gtx = if hit_x { tx_new } else { tx_cur };
                    let gty = if hit_x { ty_cur } else { ty_new };
                    if self.try_unlock_gate_hit(&pr, gtx, gty) {
                        continue;
                    }
                }
                if pr.friendly && pr.bounces > 0 {
                    pr.bounces -= 1;
                    if hit_x { pr.vx = -pr.vx; }
                    if hit_y { pr.vy = -pr.vy; }
                } else {
                    continue;
                }
            } else {
                pr.x = nx;
                pr.y = ny;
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
                    if !e.alive || e.spawn_in > 0 || pr.hit_ids.contains(&ei) { continue; }
                    let (ehw, eh) = match e.kind {
                        EnemyKind::IronSentinel => (18.0, 40.0),
                        EnemyKind::PyroArchon => (18.0, 32.0),
                        EnemyKind::SolarSovereign => (20.0, 38.0),
                        _ => (10.0, 18.0),
                    };
                    let ey_mid = if matches!(e.kind, EnemyKind::FlutterWisp | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { e.y } else { e.y - eh * 0.5 };
                    if (pr.x - e.x).abs() < ehw + pr.size as f32 * 0.5
                        && (pr.y - ey_mid).abs() < eh * 0.5 + pr.size as f32 * 0.5
                    {
                        if e.shielded && !pr.charged && !pr.sawblade {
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
            } else if self.world.dash_timer == 0
                && (pr.x - self.world.px).abs() < 6.0 + pr.size as f32 * 0.5
                && (pr.y - (self.world.py - 11.0)).abs() < 10.0 + pr.size as f32 * 0.5
            {
                hurt = true;
            } else {
                alive.push(pr);
            }
        }

        self.world.projectiles = alive;
        if deflected { self.audio.trigger(Sfx::Deflect); }
        for (dx, dy) in deflect_pops {
            self.world.dmg_pops.push(DamagePop {
                x: dx, y: dy, text: "DINK".into(), color: 0xB8C6DB, life: 22,
            });
        }
        for (ux, uy) in broken_urns { self.on_urn_broken(ux, uy); }
        for (ei, dmg, frost) in hits { self.damage_enemy(ei, dmg, frost); }
        if hurt { self.hurt_player(); }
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
                let armor_div = 1.0 + (self.world.boss_dps_bucket / (12.0 + biome as f32 * 4.0)).min(2.4);
                let d = ((dmg.min(cap) as f32) / armor_div).round().max(1.0) as i32;
                self.world.boss_dps_bucket += d as f32;
                d
            } else {
                dmg
            };
            shown_dmg = eff_dmg;
            e.hp -= eff_dmg;
            e.hurt_flash = 5;
            if frost { e.chill = 100; }
            // Crisp recoil knockback on regular enemies so hits feel physical!
            if !is_boss {
                let kdir = if e.x >= self.world.px { 1.0 } else { -1.0 };
                e.x = (e.x + kdir * 3.5).clamp(28.0, room_px_w - 28.0);
            }
            pop_pos = Some((e.x, e.y - if is_boss { 36.0 } else { 22.0 }));
            chain_src = Some((e.x, e.y - 10.0));
            if e.hp <= 0 {
                e.alive = false;
                killed = Some((e.x, e.y - 10.0, is_boss));
            }
        }
        if let Some((px, py)) = pop_pos {
            self.spawn_burst(px, py + 12.0, if frost { 0x9DEFFF } else { 0xFFF2A6 }, 4);
            self.world.dmg_pops.push(DamagePop {
                x: px, y: py, text: format!("{shown_dmg}"),
                color: if frost { 0x7CF3FF } else if shown_dmg >= 3 { 0xFFD23F } else { 0xFFB042 },
                life: 24,
            });
        }
        if self.world.stats.chain_level > 0 {
            if let Some((sx, sy)) = chain_src {
                let target = self.world.enemies.iter().enumerate()
                    .filter(|&(oi, oe)| oi != idx && oe.alive && oe.spawn_in == 0)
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
                if roll < 55 {
                    self.world.pickups.push(Pickup {
                        kind: if roll < 18 { PickupKind::Heart } else { PickupKind::Coin },
                        x: ex, y: ey, vx: 0.0, vy: -2.4, life: 500,
                    });
                }
            }
        } else {
            self.audio.trigger(Sfx::Hit);
        }
    }

    fn update_pickups(&mut self) {
        let px = self.world.px;
        let py = self.world.py - 10.0;
        let room_px_w = (self.world.rooms[self.world.cur_room].w as i32 * TILE) as f32;
        let floor_y = (self.world.rooms[self.world.cur_room].h as i32 - 2) as f32 * 16.0;
        let mut healed = 0;
        let mut gained_gold = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in self.world.pickups.drain(..) {
            if pk.life == 0 { continue; }
            pk.life -= 1;
            pk.vy = (pk.vy + 0.25).min(5.0);
            pk.vx *= 0.94;
            pk.x = (pk.x + pk.vx).clamp(24.0, room_px_w - 24.0);
            pk.y += pk.vy;
            if pk.y >= floor_y { pk.y = floor_y; pk.vy = 0.0; }
            if (pk.x - px).abs() < 13.0 && (pk.y - py).abs() < 16.0 {
                match pk.kind {
                    PickupKind::Coin => gained_gold += 1,
                    PickupKind::Heart => healed += 2,
                }
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        if gained_gold > 0 { self.world.gold += gained_gold; self.audio.trigger(Sfx::Pickup); }
        if healed > 0 { self.world.hp = (self.world.hp + healed).min(self.world.stats.max_hp); self.audio.trigger(Sfx::Pickup); }
    }

    fn hurt_player(&mut self) {
        self.hurt_player_dmg(1);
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
            let spread = if dir == 0.0 {
                if i % 2 == 0 { -1.0 } else { 1.0 }
            } else {
                dir
            };
            let spd = 0.55 + (i as f32 * 0.28);
            self.world.particles.push(Particle {
                x: x + spread * 2.0,
                y: y - 1.5,
                vx: spread * spd,
                vy: -0.6 - (i as f32 % 3.0) * 0.25,
                color: if i % 2 == 0 { 0xD4C8E8 } else { 0x8F82A8 },
                life: 10 + (i as u16 * 2),
                size: if i % 2 == 0 { 3 } else { 2 },
            });
        }
    }

    fn spawn_burst(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU + self.world.tick as f32 * 0.2;
            let spd = 1.0 + ((i * 5 + self.world.tick as usize) % 5) as f32 * 0.5;
            self.world.particles.push(Particle {
                x, y,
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
        for mut pt in self.world.particles.drain(..) {
            pt.x += pt.vx;
            pt.y += pt.vy;
            pt.vy += 0.14;
            if pt.life > 1 { pt.life -= 1; keep.push(pt); }
        }
        self.world.particles = keep;
    }

    fn render_room_into_prev(&mut self) {
        let mut buf = std::mem::take(&mut self.prev_room_fb);
        if buf.len() != SCREEN_W * SCREEN_H { buf.resize(SCREEN_W * SCREEN_H, 0); }
        self.render_room_to(&mut buf);
        self.prev_room_fb = buf;
    }

    fn draw_world_door(&self, fb: &mut [u32], room: &WorldRoom, side: DoorSide, dest_kind: RoomKind, open: bool, cam_x: i32, cam_y: i32, sx_off: i32, sy_off: i32) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x7A1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x8F6519, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            _ => (0x4A4169, 0x7CF3FF, if pulse { 0xFFFFFF } else { 0x7CF3FF }),
        };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, ox, y - 4, 18, 72, 0x100B18);
                fill_rect(fb, ox, y - 2, 16, 68, frame_c);
                if open {
                    fill_rect(fb, ox, y + 2, 12, 60, 0x0A0812);
                    fill_rect(fb, ox + 12, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, ox + 18, y + 26, "<", glow_c, 1);
                } else {
                    fill_rect(fb, ox + 4, y + 2, 8, 60, accent_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 18 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y - 4, 18, 72, 0x100B18);
                fill_rect(fb, x + 2, y - 2, 16, 68, frame_c);
                if open {
                    fill_rect(fb, x + 6, y + 2, 12, 60, 0x0A0812);
                    fill_rect(fb, x + 4, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, x - 6, y + 26, ">", glow_c, 1);
                } else {
                    fill_rect(fb, x + 6, y + 2, 8, 60, accent_c);
                }
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                fill_rect(fb, x - 4, oy, 72, 28, 0x100B18);
                fill_rect(fb, x - 2, oy, 68, 26, frame_c);
                if open {
                    fill_rect(fb, x + 2, oy, 60, 22, 0x0A0812);
                    fill_rect(fb, x - 2, oy + 22, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 28, "^", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, oy + 16, 60, 6, accent_c);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x - 4, y - 2, 72, 34, 0x100B18);
                fill_rect(fb, x - 2, y, 68, 32, frame_c);
                if open {
                    fill_rect(fb, x + 2, y, 60, 6, glow_c);
                    fill_rect(fb, x + 2, y + 6, 60, 24, 0x0A0812);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, y, 60, 6, accent_c);
                }
            }
        }
    }

    fn draw_gate_overlay(&self, fb: &mut [u32], room: &WorldRoom, side: DoorSide, kind: GateKind, cam_x: i32, cam_y: i32, sx_off: i32, sy_off: i32) {
        let col = kind.color();
        let pulse = (self.world.tick / 10) % 2 == 0;
        let bright = if pulse { 0xFFFFFF } else { col };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, 2 + ox, y, 14, 64, 0x100B18);
                fill_rect(fb, 4 + ox, y + 2, 10, 60, col);
                draw_text_shadow(fb, 18 + ox, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 16 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y, 14, 64, 0x100B18);
                fill_rect(fb, x + 2, y + 2, 10, 60, col);
                draw_text_shadow(fb, x - 40, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                fill_rect(fb, x, 18 + oy, 64, 14, 0x100B18);
                fill_rect(fb, x + 2, 20 + oy, 60, 10, col);
                if kind == GateKind::ThreeSeals {
                    for s in 0..3u8 {
                        let lit = (self.world.seals & (1u8 << s)) != 0;
                        fill_rect(fb, x + 10 + s as i32 * 18, 36 + oy, 8, 8, if lit { 0xFFD23F } else { 0x2D2440 });
                        stroke_rect(fb, x + 10 + s as i32 * 18, 36 + oy, 8, 8, if lit { 0xFFFFFF } else { 0x7A7096 });
                    }
                    draw_text_shadow(fb, x + 2, 48 + oy, "3 SEALS", bright, 1);
                } else {
                    draw_text_shadow(fb, x + 14, 36 + oy, kind.label(), bright, 1);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x, y - 2, 64, 10, 0x100B18);
                fill_rect(fb, x + 2, y, 60, 6, col);
                draw_text_shadow(fb, x + 6, y - 14, kind.label(), bright, 1);
            }
        }
    }

    fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.shake > 0 { ((self.world.tick as i32 * 7) % 5) - 2 } else { 0 };
        let sy_off = if self.world.shake > 0 { ((self.world.tick as i32 * 13) % 5) - 2 } else { 0 };
        let cam_xi = self.world.cam_x.round() as i32;
        let cam_yi = self.world.cam_y.round() as i32;
        let ox = sx_off - cam_xi;
        let oy = sy_off - cam_yi;
        let room = &self.world.rooms[self.world.cur_room];
        let b_info = floor_biome(room.biome);

        // 1. Rich parallax biome backdrop (stained glass / aqueducts / gears / lava / astrolabe!)
        draw_biome_backdrop(fb, b_info, room.kind, self.world.tick, self.world.px, sx_off, sy_off);

        // 2. Flickering wall torches with warm radial glow halos
        for &(tx, ty) in &room.torches {
            let flick = ((self.world.tick / 4 + tx as u32) % 3) as i32;
            fill_rect_alpha(fb, tx - 24 + ox, ty - 26 + oy, 48, 48, b_info.mote_color, 18 + flick as u32 * 4);
            fill_rect_alpha(fb, tx - 14 + ox, ty - 16 + oy, 28, 28, b_info.mote_color, 38 + flick as u32 * 8);
            fill_rect(fb, tx - 2 + ox, ty + oy, 4, 10, 0x4A3022);
            fill_rect(fb, tx - 3 + ox, ty - 6 - flick + oy, 6, 7 + flick, b_info.mote_color);
            fill_rect(fb, tx - 1 + ox, ty - 3 + oy, 2, 4, 0xFFF7B8);
        }
        for m in 0..12u32 {
            let mx = ((m * 41 + room.biome * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 20 - (((self.world.tick + m * 23) % 230) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 4.0) as i32;
            fill_rect_alpha(fb, mx + drift, my, 2, 2, b_info.mote_color, 95);
        }

        // 3. Neighbor-aware textured masonry tiles, moss/vines, corbelled ledges & gleaming spikes!
        let down_open = !self.room_boss_locked() && self.side_locked_gate(DoorSide::Down).is_none();
        draw_room_tiles(fb, room, b_info, cam_xi, cam_yi, sx_off, sy_off, down_open, self.world.tick);

        // Doors + Locked Ability Gates! (World-positioned across wide halls & tall shafts!)
        let boss_lock = self.room_boss_locked();
        if room.door_l { self.draw_world_door(fb, room, DoorSide::Left, self.door_dest_kind(-1, 0), !boss_lock && self.side_locked_gate(DoorSide::Left).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_r { self.draw_world_door(fb, room, DoorSide::Right, self.door_dest_kind(1, 0), !boss_lock && self.side_locked_gate(DoorSide::Right).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_u { self.draw_world_door(fb, room, DoorSide::Up, self.door_dest_kind(0, -1), !boss_lock && self.side_locked_gate(DoorSide::Up).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_d { self.draw_world_door(fb, room, DoorSide::Down, self.door_dest_kind(0, 1), !boss_lock && self.side_locked_gate(DoorSide::Down).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if boss_lock {
            draw_text_shadow(fb, 206 + sx_off, 48 + sy_off, "BOSS SEALED", if (self.world.tick / 12) % 2 == 0 { 0xFF6B6B } else { 0xFFE26A }, 1);
        }
        for g in &room.gates {
            if !self.is_gate_unlocked(g.kind, g.flag_id) {
                self.draw_gate_overlay(fb, room, g.side, g.kind, cam_xi, cam_yi, sx_off, sy_off);
            }
        }

        // Save Shrine beacon!
        if let Some((shx, shy)) = room.shrine {
            let cx = shx as i32 + ox;
            let by = shy as i32 + oy;
            let bob = ((self.world.tick as f32 * 0.1).sin() * 3.0) as i32;
            fill_rect_alpha(fb, cx - 18, by - 46, 36, 46, 0x57E37A, 40);
            fill_rect(fb, cx - 10, by - 10, 20, 10, 0x263B3A);
            fill_rect(fb, cx - 12, by - 12, 24, 3, 0x57E37A);
            fill_rect(fb, cx - 5, by - 32 + bob, 10, 14, 0xB8FFCA);
            fill_rect(fb, cx - 3, by - 30 + bob, 6, 10, 0xFFFFFF);
            if (self.world.px - shx).abs() < 46.0 && (self.world.py - shy).abs() < 46.0 {
                let txt = "UP: SAVE & HEAL";
                draw_text_shadow(fb, cx - txt.len() as i32 * 3, by - 50, txt, 0xB8FFCA, 1);
            }
        }

        // Urns
        for u in &room.urns {
            if !u.broken { draw_urn(fb, u.x as i32 + ox, u.y as i32 + oy); }
        }

        // Pedestals
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + ox, p.y as i32 + oy, p.kind, 0, self.world.gold, self.world.tick);
                if (self.world.px - p.x).abs() < 46.0 && (self.world.py - p.y).abs() < 56.0 {
                    let (label, desc, lcol) = match p.kind {
                        PedestalKind::Relic(it) | PedestalKind::AltarDeal(it) => (it.name(), it.desc(), it.color()),
                        PedestalKind::HeartPotion => ("HEART POTION", "FULL HP", 0xFF5A8A),
                        PedestalKind::SoulOrb => ("SOUL SHIELD", "+2 BLUE SHIELDS", 0x5CEBFF),
                    };
                    draw_text_shadow(fb, p.x as i32 - desc.len() as i32 * 3 + ox, p.y as i32 - 54 + oy, desc, 0xB8C6DB, 1);
                    draw_text_shadow(fb, p.x as i32 - label.len() as i32 * 3 + ox, p.y as i32 - 64 + oy, label, lcol, 1);
                    draw_text_shadow(fb, p.x as i32 - 24 + ox, p.y as i32 - 74 + oy, "UP: TAKE", 0xFFF2A6, 1);
                }
            }
        }

        // Afterimages & Pickups
        for &(ax, ay, _fr, life) in &self.world.afterimages {
            fill_rect_alpha(fb, ax as i32 - 7 + ox, ay as i32 - 22 + oy, 14, 22, 0xFFB042, life as u32 * 18);
        }
        for pk in &self.world.pickups {
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy;
            match pk.kind {
                PickupKind::Coin => draw_coin_icon(fb, x, y, self.world.tick),
                PickupKind::Heart => {
                    fill_rect(fb, x - 4, y - 4, 8, 8, 0x170E1A);
                    fill_rect(fb, x - 3, y - 3, 6, 6, 0xFF5A8A);
                    put_px(fb, x - 2, y - 2, 0xFFFFFF);
                }
            }
        }

        // Enemies
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            if e.spawn_in > 0 {
                let r = (e.spawn_in as i32 / 2) + 4;
                stroke_rect(fb, ex - r, ey - 10 - r, r * 2, r * 2, if e.is_elite { 0xFFD23F } else { 0x7CF3FF });
                continue;
            }
            if e.is_elite {
                stroke_rect(fb, ex - 11, ey - 20, 22, 21, if (self.world.tick / 4) % 2 == 0 { 0xFFD23F } else { 0xFF4757 });
            }
            let ch = e.chill > 0 || self.world.chrono_slow > 0;
            match e.kind {
                EnemyKind::HardHat => draw_hardhat(fb, ex, ey, e.shielded, ch, e.telegraph, self.world.tick),
                EnemyKind::Gargoyle => {
                    if e.telegraph {
                        let dx = self.world.px - e.x;
                        let dy = (self.world.py - 11.0) - (e.y - 12.0);
                        for step in 1..10 {
                            let t = step as f32 / 10.0;
                            fill_rect(fb, (e.x + dx * t) as i32 + ox, (e.y - 12.0 + dy * t) as i32 + oy, 2, 2, 0xFFE26A);
                        }
                    }
                    draw_gargoyle(fb, ex, ey, self.world.px >= e.x, ch, e.telegraph);
                }
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, ch, self.world.tick),
                EnemyKind::HopSlime => draw_slime(fb, ex, ey, e.vy, ch, e.telegraph),
                EnemyKind::IronSentinel => {
                    draw_iron_sentinel(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFFE26A, 0xFF5A5A);
                }
                EnemyKind::PyroArchon => {
                    draw_pyro_archon(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFF4757, 0xFF7B29);
                }
                EnemyKind::SolarSovereign => {
                    draw_solar_sovereign(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFFF2A6, 0xFFD23F);
                }
            }
            if !matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                fill_rect(fb, ex - 8, ey - 24, bw, 3, 0x101321);
                fill_rect(fb, ex - 8, ey - 24, fw, 3, 0xFF5A5A);
            }
        }

        // Arcs, damage pops, projectiles
        for a in &self.world.arcs {
            for s in 0..10 {
                let t = s as f32 / 10.0;
                let jit = if s % 2 == 0 { 2.0 } else { -2.0 };
                fill_rect(fb, (a.x0 + (a.x1 - a.x0) * t) as i32 + ox, (a.y0 + (a.y1 - a.y0) * t + jit) as i32 + oy, 2, 2, 0x6EF7FF);
            }
        }
        for d in &self.world.dmg_pops {
            draw_text_shadow(fb, d.x as i32 - d.text.len() as i32 * 3 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let sz = pr.size;
            fill_rect(fb, x - sz / 2 - 1, y - sz / 2 - 1, sz + 2, sz + 2, 0x170E1A);
            fill_rect(fb, x - sz / 2, y - sz / 2, sz, sz, if pr.friendly { pr.color } else { 0xFF2E6E });
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        // Player
        if self.world.mode != Mode::Dead {
            let charge_lv = if self.world.charge_ticks >= 44 { 2 } else if self.world.charge_ticks >= 16 { 1 } else { 0 };
            draw_mage_themed(
                fb,
                self.world.px as i32 + ox,
                self.world.py as i32 + oy,
                self.world.facing_right,
                self.world.on_ground,
                self.world.vx.abs() > 0.2,
                self.world.dash_timer > 0,
                self.world.cast_anim > 0,
                self.world.hurt_timer > 0 && (self.world.tick & 2) == 0,
                charge_lv,
                self.world.mage_class.palette(),
                self.world.tick,
            );
            let n = self.world.stats.shield_orbs;
            let base_ang = self.world.tick as f32 * 0.09;
            for i in 0..n {
                let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
                let orx = (self.world.px + ang.cos() * 26.0) as i32 + ox;
                let ory = (self.world.py - 12.0 + ang.sin() * 26.0) as i32 + oy;
                fill_rect(fb, orx - 4, ory - 4, 8, 8, 0x170E1A);
                fill_rect(fb, orx - 3, ory - 3, 6, 6, 0x57E37A);
                put_px(fb, orx - 1, ory - 1, 0xE8FFE8);
            }
        }

        for pt in &self.world.particles {
            fill_rect(fb, pt.x as i32 + ox, pt.y as i32 + oy, pt.size, pt.size, pt.color);
        }

        // Expanding shockwave rings on dash & enemy kills!
        for &(swx, swy, life, col) in &self.world.shockwaves {
            let r = (22 - life as i32).max(4) + 2;
            stroke_rect(fb, swx as i32 - r + ox, swy as i32 - r + oy, r * 2, r * 2, col);
        }

        // Staff muzzle flare on cast!
        if self.world.muzzle_flash > 0 && self.world.mode != Mode::Dead {
            let dir = if self.world.facing_right { 1 } else { -1 };
            let mx = self.world.px as i32 + dir * 13 + ox;
            let my = self.world.py as i32 - 14 + oy;
            let sz = 4 + self.world.muzzle_flash as i32 * 2;
            fill_rect_alpha(fb, mx - sz / 2, my - sz / 2, sz, sz, 0xFFF2A6, 175);
            fill_rect(fb, mx - 2, my - 2, 4, 4, 0xFFFFFF);
        }

        // Soft edge vignette framing the room like a lit lantern diorama!
        draw_vignette(fb);
    }

    fn draw_boss_bar(&self, fb: &mut [u32], hp: i32, max_hp: i32, rim: u32, fill: u32) {
        let max_h = 90;
        let fill_h = ((hp.max(0) * max_h) / max_hp.max(1)).min(max_h);
        fill_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, 0x101321);
        stroke_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, rim);
        fill_rect(fb, SCREEN_W as i32 - 20, 66 + (max_h - fill_h), 6, fill_h, if hp <= max_hp / 2 { 0xFF2E4C } else { fill });
    }

    fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 224);
        stroke_rect(fb, 20, 14, 440, 242, 0xFFB042);
        draw_text_shadow(fb, 34, 24, "WORLD MAP", 0xFFB042, 2);
        let pct = self.meta.completion_pct(self.world.rooms.len());
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(
            fb,
            234,
            26,
            &format!("SEALS {}/3   {}%   TIME {}:{:02}", self.world.seals_count(), pct, secs / 60, secs % 60),
            0xFFE26A,
            1,
        );

        // Draw interconnected 22-room progression map (gx -3..=+4, gy -3..=+2)!
        let ox = 200;
        let oy = 132;
        let step_x = 34;
        let step_y = 26;
        for (i, r) in self.world.rooms.iter().enumerate() {
            let rx = ox + r.gx * step_x;
            let ry = oy + r.gy * step_y;
            if !r.visited {
                stroke_rect(fb, rx, ry, 24, 16, 0x262038);
                continue;
            }
            let b_col = match r.biome {
                1 => 0x5B4C8C,
                2 => 0x2D8E9B,
                3 => 0xB58D54,
                4 => 0xC44932,
                _ => 0xE6C46A,
            };
            // Bridges
            if r.door_r { fill_rect(fb, rx + 24, ry + 6, 10, 4, 0x8A82A6); }
            if r.door_d { fill_rect(fb, rx + 10, ry + 16, 4, 10, 0x8A82A6); }
            fill_rect(fb, rx, ry, 24, 16, b_col);
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF4757
            } else if r.shrine.is_some() {
                0x57E37A
            } else {
                0x1B162B
            };
            stroke_rect(fb, rx, ry, 24, 16, border);
            if r.shrine.is_some() {
                draw_text(fb, rx + 9, ry + 5, "S", 0xB8FFCA, 1);
            } else if r.kind == RoomKind::Boss {
                let done = r.boss_id.map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0).unwrap_or(false);
                draw_text(fb, rx + 9, ry + 5, if done { "V" } else { "B" }, if done { 0xFFD23F } else { 0xFFFFFF }, 1);
            } else if r.pedestals.iter().any(|p| !p.taken) {
                fill_rect(fb, rx + 9, ry + 5, 6, 6, 0xFFE26A);
            }
        }

        // Current room & collected relics strip at bottom
        let cur = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 34, 212, &format!("LOCATION: {}  ({})", cur.name, floor_biome(cur.biome).name), 0x7CF3FF, 1);
        draw_text_shadow(fb, 34, 226, &format!("RELICS ({}):  GOLD: {}   DEATHS: {}", self.world.items.len(), self.world.gold, self.world.deaths), 0xECFCFF, 1);
        for (i, &it) in self.world.items.iter().enumerate() {
            draw_item_icon(fb, 34 + i as i32 * 13, 238, it);
        }
        draw_text_shadow(fb, 314, 240, "TAB/P/SELECT: RESUME", 0x9C94B8, 1);
    }

    pub fn render(&mut self) {
        let mut cur_buf = std::mem::take(&mut self.cur_room_fb);
        if cur_buf.len() != SCREEN_W * SCREEN_H { cur_buf.resize(SCREEN_W * SCREEN_H, 0); }
        self.render_room_to(&mut cur_buf);

        if let Some(ref tr) = self.transition {
            let p = (tr.frame as f32) / (TRANS_FRAMES as f32);
            let ease = 1.0 - (1.0 - p) * (1.0 - p);
            let off_x = (tr.dx as f32 * SCREEN_W as f32 * ease) as i32;
            let off_y = (tr.dy as f32 * SCREEN_H as f32 * ease) as i32;
            for y in 0..SCREEN_H as i32 {
                for x in 0..SCREEN_W as i32 {
                    let px_old = x + off_x;
                    let py_old = y + off_y;
                    let dst = (y as usize) * SCREEN_W + (x as usize);
                    if (0..SCREEN_W as i32).contains(&px_old) && (0..SCREEN_H as i32).contains(&py_old) {
                        self.fb[dst] = self.prev_room_fb[(py_old as usize) * SCREEN_W + (px_old as usize)];
                    } else {
                        let px_new = (x + off_x - tr.dx * SCREEN_W as i32).clamp(0, SCREEN_W as i32 - 1);
                        let py_new = (y + off_y - tr.dy * SCREEN_H as i32).clamp(0, SCREEN_H as i32 - 1);
                        self.fb[dst] = cur_buf[(py_new as usize) * SCREEN_W + (px_new as usize)];
                    }
                }
            }
        } else {
            self.fb.copy_from_slice(&cur_buf);
        }
        self.cur_room_fb = cur_buf;

        if self.world.mode == Mode::Title {
            let mut title_fb = vec![0u32; SCREEN_W * SCREEN_H];
            self.render_title_screen(&mut title_fb);
            self.fb = title_fb;
            return;
        }

        if self.world.mode == Mode::Paused {
            let mut copy = self.fb.clone();
            self.render_pause_map(&mut copy);
            self.fb = copy;
            return;
        }
        if self.world.mode == Mode::PauseMenu {
            let mut copy = self.fb.clone();
            self.render_pause_menu(&mut copy);
            self.fb = copy;
            return;
        }
        if self.world.mode == Mode::StatsView {
            let mut copy = self.fb.clone();
            self.render_stats_view(&mut copy);
            self.fb = copy;
            return;
        }

        let fb = &mut self.fb;
        if self.world.mode != Mode::Title {
            fill_rect_alpha(fb, 6, 4, 376, 22, 0x0B0814, 190);
            stroke_rect(fb, 6, 4, 376, 22, 0xFFB042);
            let mut pip_x = 12;
            for i in 0..self.world.stats.max_hp.min(14) {
                let col = if i < self.world.hp { 0xFFB042 } else { 0x261B33 };
                fill_rect(fb, pip_x, 9, 5, 11, col);
                if i < self.world.hp { put_px(fb, pip_x + 1, 10, 0xFFF2A6); }
                pip_x += 7;
            }
            for _ in 0..self.world.soul_hp.min(4) {
                fill_rect(fb, pip_x, 9, 5, 11, 0x38D1FF);
                put_px(fb, pip_x + 1, 10, 0xFFFFFF);
                pip_x += 7;
            }
            let ix = pip_x.max(120) + 6;
            draw_text_shadow(fb, ix, 11, &format!("SEALS:{}/3", self.world.seals_count()), 0xFFD23F, 1);
            let sp_x = ix + 70;
            draw_text_shadow(fb, sp_x, 11, "SP", 0xFFF2A6, 1);
            for k in 0..3u8 {
                let px = sp_x + 16 + k as i32 * 8;
                fill_rect(fb, px, 10, 6, 9, if k < self.world.spell_charges { 0xFFD23F } else { 0x2A203A });
                stroke_rect(fb, px, 10, 6, 9, if k < self.world.spell_charges { 0xFFE26A } else { 0x4A4169 });
            }
            draw_text_shadow(fb, sp_x + 44, 11, "START:MENU", 0x7CF3FF, 1);

            // Mini-map top-right
            let mm_x = SCREEN_W as i32 - 64;
            let mm_y = 6;
            fill_rect_alpha(fb, mm_x - 4, mm_y - 2, 62, 42, 0x0B0814, 190);
            stroke_rect(fb, mm_x - 4, mm_y - 2, 62, 42, 0x6A618F);
            for (ri, r) in self.world.rooms.iter().enumerate() {
                if !r.visited { continue; }
                let rx = mm_x + (r.gx + 3) * 7;
                let ry = mm_y + (r.gy + 3) * 6;
                let col = if ri == self.world.cur_room {
                    0xFFFFFF
                } else if r.kind == RoomKind::Boss {
                    0xFF5A5A
                } else if r.shrine.is_some() {
                    0x57E37A
                } else if r.pedestals.iter().any(|p| !p.taken) {
                    0xFFE26A
                } else {
                    0x7CF3FF
                };
                fill_rect(fb, rx, ry, 5, 4, col);
            }

            // Room name toast
            if self.world.room_toast > 0 {
                let r = &self.world.rooms[self.world.cur_room];
                let lbl = r.name;
                fill_rect_alpha(fb, 140, 30, 200, 14, 0x090612, 165);
                draw_text_shadow(fb, 240 - lbl.len() as i32 * 3, 33, lbl, floor_biome(r.biome).mote_color, 1);
            }

            for (idx, &it) in self.world.items.iter().take(18).enumerate() {
                draw_item_icon(fb, 8 + idx as i32 * 12, 32, it);
            }

            if let Some((ref t1, ref t2, col, _)) = self.world.banner {
                fill_rect_alpha(fb, 108, 50, 264, 32, 0x0B0814, 214);
                stroke_rect(fb, 108, 50, 264, 32, col);
                draw_text_shadow(fb, 240 - t1.len() as i32 * 3, 56, t1, col, 1);
                draw_text_shadow(fb, 240 - t2.len() as i32 * 3, 68, t2, 0xECFCFF, 1);
            }

            // Stylized Hollow Knight / Castlevania-inspired Biome Discovery Title Card!
            if let Some((biome_id, frames_left)) = self.world.biome_card {
                let elapsed = 180u16.saturating_sub(frames_left);
                let alpha = if elapsed < 24 {
                    (elapsed as u32 * 220) / 24
                } else if frames_left < 36 {
                    (frames_left as u32 * 220) / 36
                } else {
                    220
                };
                let b = floor_biome(biome_id);
                let cy = 86;
                // Soft dark ribbon wash fading across the screen
                fill_rect_alpha(fb, 24, cy - 26, SCREEN_W as i32 - 48, 56, 0x07050E, (alpha * 7) / 10);
                fill_rect_alpha(fb, 54, cy - 28, SCREEN_W as i32 - 108, 60, 0x07050E, alpha / 3);
                // Tapered ornamental top & bottom rule lines with diamond flourishes!
                let line_w = ((alpha * 256) / 220) as i32;
                let lx = 240 - line_w / 2;
                fill_rect_alpha(fb, lx, cy - 18, line_w, 2, b.mote_color, alpha);
                fill_rect_alpha(fb, lx, cy + 22, line_w, 2, b.mote_color, alpha);
                if line_w > 40 {
                    // Small diamond center & end ornaments
                    fill_rect_alpha(fb, 238, cy - 20, 4, 5, 0xFFF7B8, alpha);
                    fill_rect_alpha(fb, lx - 3, cy - 19, 4, 4, b.mote_color, alpha);
                    fill_rect_alpha(fb, lx + line_w - 1, cy - 19, 4, 4, b.mote_color, alpha);
                    fill_rect_alpha(fb, 238, cy + 20, 4, 5, 0xFFF7B8, alpha);
                    fill_rect_alpha(fb, lx - 3, cy + 21, 4, 4, b.mote_color, alpha);
                    fill_rect_alpha(fb, lx + line_w - 1, cy + 21, 4, 4, b.mote_color, alpha);
                }
                if alpha > 75 {
                    let title_x = 240 - (b.name.len() as i32 * 6);
                    draw_text_shadow(fb, title_x, cy - 10, b.name, 0xFFF7E0, 2);
                    let sub_x = 240 - (b.sub.len() as i32 * 3);
                    draw_text_shadow(fb, sub_x, cy + 10, b.sub, b.mote_color, 1);
                }
            }
        }

        if self.world.boss_intro > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            fill_rect_alpha(fb, 0, 74, SCREEN_W as i32, 116, 0x09040C, 224);
            fill_rect(fb, 0, 74, SCREEN_W as i32, 3, 0xFFD23F);
            fill_rect(fb, 0, 187, SCREEN_W as i32, 3, 0xFFD23F);
            draw_mage_themed(fb, 110, 164, true, true, false, false, true, false, 2, self.world.mage_class.palette(), self.world.tick);
            draw_text_shadow(fb, 226, 120, "VS", 0xFFD23F, 3);
            match r.spawns.first().map(|s| s.kind) {
                Some(EnemyKind::SolarSovereign) => draw_solar_sovereign(fb, 368, 134, false, false, true, self.world.tick),
                Some(EnemyKind::PyroArchon) => draw_pyro_archon(fb, 368, 134, false, false, true, self.world.tick),
                _ => draw_iron_sentinel(fb, 368, 168, false, false, true, self.world.tick),
            }
            draw_text_shadow(fb, 66, 86, "AMBER MAGE", 0xFFB042, 1);
            draw_text_shadow(fb, 300, 86, r.boss_name, 0xFFF2A6, 1);
        }

        if self.show_debug {
            stroke_rect(fb, self.world.px as i32 - 6, self.world.py as i32 - 22, 12, 22, 0x00FF88);
            draw_text(
                fb,
                8,
                SCREEN_H as i32 - 12,
                &format!("ROOM:{} SEALS:{}/3 GATES:{:05b}", self.world.cur_room, self.world.seals_count(), self.world.gates_open),
                0x88FFCC,
                1,
            );
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 100, 86, 280, 92, 0x0B0814, 224);
                stroke_rect(fb, 100, 86, 280, 92, 0xFF5A5A);
                draw_text_shadow(fb, 148, 100, "FALL OF MAGE", 0xFF7B7B, 2);
                draw_text_shadow(fb, 128, 126, &format!("SEALS {}/3  |  DEATHS {}  |  RELICS {}", self.world.seals_count(), self.world.deaths, self.world.items.len()), 0xFFE26A, 1);
                draw_text_shadow(fb, 120, 148, "ENTER/A: RESPAWN AT LAST SHRINE", 0x7CF3FF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 84, 70, 312, 118, 0x0B0814, 232);
                stroke_rect(fb, 84, 70, 312, 118, 0xFFD23F);
                draw_text_shadow(fb, 168, 84, "VICTORY!", 0xFFD23F, 3);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 126, 116, &format!("COMPLETION {}%  ·  TIME {}:{:02}", self.meta.completion_pct(self.world.rooms.len()), secs / 60, secs % 60), 0xFFF2A6, 1);
                draw_text_shadow(fb, 128, 132, &format!("RELICS {}  |  DEATHS {}  |  WINS {}", self.world.items.len(), self.world.deaths, self.meta.wins), 0x9EFFE2, 1);
                draw_text_shadow(fb, 108, 158, "ENTER/A: ROAM WORLD   |   UP: NEW GAME", 0x7CF3FF, 1);
            }
            Mode::Title | Mode::Playing | Mode::PauseMenu | Mode::StatsView | Mode::Paused => {}
        }
    }

    fn render_title_screen(&self, fb: &mut [u32]) {
        // 1. Twilight sky gradient warming into deep amber along the horizon
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 150 {
                (11 + t / 6, 8 + t / 12, 27 + t / 9)
            } else {
                let h = t - 150;
                (36 + h / 2, 20 + h / 5, 43 - (h / 4).min(24))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }

        // 2. Twinkling stars
        for s in 0..46u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 128) as i32 + 4;
            let blink = ((self.world.tick / 14 + s * 3) % 5) == 0;
            put_px(fb, sx, sy, if blink { 0xFFF7B8 } else if s % 3 == 0 { 0x9DEFFF } else { 0x6F6594 });
        }

        // 3. Radiant full moon halo behind the Citadel spire
        let mx = 240;
        let my = 92;
        fill_rect_alpha(fb, mx - 48, my - 48, 96, 96, 0xFFB042, 28);
        fill_rect_alpha(fb, mx - 34, my - 34, 68, 68, 0xFFE26A, 48);
        fill_rect(fb, mx - 24, my - 24, 48, 48, 0xFFF2C2);
        fill_rect(fb, mx - 18, my - 28, 36, 56, 0xFFF2C2);
        fill_rect(fb, mx - 28, my - 18, 56, 36, 0xFFF2C2);

        // 4. Flanking pixel Citadel towers & distant castle silhouette
        let castle = 0x161024;
        let castle_hi = 0x2B2042;
        fill_rect(fb, 0, 148, 128, 90, castle);
        fill_rect(fb, 352, 148, 128, 90, castle);
        // Left & right tall spires
        for &(tx, th) in &[(24, 96), (72, 118), (382, 118), (432, 96)] {
            fill_rect(fb, tx, 232 - th, 28, th, castle);
            fill_rect(fb, tx + 2, 232 - th, 4, th, castle_hi);
            // Pointed roof
            for r in 0..16i32 {
                fill_rect(fb, tx + 13 - r / 2, 232 - th - 16 + r, r + 2, 1, castle);
            }
            // Lit warm amber tower windows
            let wcol = if (self.world.tick / 20 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xE86318 };
            fill_rect(fb, tx + 11, 232 - th + 18, 6, 10, wcol);
            fill_rect(fb, tx + 11, 232 - th + 42, 6, 10, wcol);
        }

        // 5. Stone bridge deck & twin flickering braziers
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x1B142B);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 4, 0x675C8E);
        for bx in (0..SCREEN_W as i32).step_by(24) {
            stroke_rect(fb, bx, 228, 24, 16, 0x2B2042);
        }
        for &fx in &[156, 324] {
            let fl = ((self.world.tick / 4 + fx as u32) % 3) as i32;
            fill_rect_alpha(fb, fx - 16, 194, 32, 32, 0xFF8838, 42 + fl as u32 * 8);
            fill_rect(fb, fx - 5, 214, 10, 10, 0x4A3A4F);
            fill_rect(fb, fx - 4, 206 - fl, 8, 9 + fl, 0xFF6B2B);
            fill_rect(fb, fx - 2, 209, 4, 5, 0xFFF7B8);
        }

        // 6. Floating embers rising lazily across the title
        for m in 0..16u32 {
            let ex = ((m * 31 + 14) % (SCREEN_W as u32 - 20)) as i32 + 10;
            let ey = 230 - (((self.world.tick + m * 19) % 210) as i32);
            fill_rect_alpha(fb, ex, ey, 2, 2, if m % 2 == 0 { 0xFFD23F } else { 0xFF7B29 }, 135);
        }

        // 7. Heroic Amber Mage standing on the bridge
        draw_mage_themed(
            fb,
            240,
            224,
            true,
            true,
            false,
            false,
            (self.world.tick / 45) % 2 == 0,
            false,
            2,
            self.world.mage_class.palette(),
            self.world.tick,
        );

        // 8. Title Banner
        draw_text_shadow(fb, 114, 22, "AMBER MAGE", 0xFFB042, 4);
        fill_rect(fb, 132, 56, 216, 2, 0xFFD23F);
        draw_text_shadow(fb, 166, 63, "CITADEL OF THE SEALS", 0xFFF2C2, 1);

        // 9. Selectable Menu Card (includes EXIT!)
        let labels: &[&str] = if self.meta.has_save {
            &["CONTINUE", "NEW GAME", "CONTROLS", "EXIT"]
        } else {
            &["NEW GAME", "CONTROLS", "EXIT"]
        };
        let box_h = labels.len() as i32 * 16 + 18;
        fill_rect_alpha(fb, 164, 108, 152, box_h, 0x0B0814, 208);
        stroke_rect(fb, 164, 108, 152, box_h, 0xFFB042);
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.title_cursor;
            let y = 118 + i as i32 * 16;
            if sel {
                fill_rect_alpha(fb, 170, y - 2, 140, 13, 0xFFB042, 65);
                draw_text_shadow(fb, 180, y, ">", 0xFFF2A6, 1);
            }
            draw_text_shadow(fb, 194, y, lbl, if sel { 0xFFF7B8 } else { 0xB8C6DB }, 1);
        }

        if self.meta.has_save {
            let st = format!(
                "SAVE {}%  ·  SEALS {}/3  ·  RELICS {}",
                self.meta.completion_pct(self.world.rooms.len()),
                self.meta.seals_count(),
                self.meta.items_count()
            );
            draw_text_shadow(fb, 240 - st.len() as i32 * 3, 242, &st, 0xFFD23F, 1);
        } else {
            draw_text_shadow(fb, 136, 242, "UP/DOWN: SELECT   ENTER/Z: CONFIRM", 0xC8D4E8, 1);
        }

        // Optional Controls Reference Modal
        if self.world.show_controls {
            fill_rect_alpha(fb, 56, 78, 368, 138, 0x090612, 238);
            stroke_rect(fb, 56, 78, 368, 138, 0x7CF3FF);
            draw_text_shadow(fb, 198, 90, "CONTROLS", 0x7CF3FF, 2);
            draw_text_shadow(fb, 76, 118, "MOVE / AIM       : ARROWS / WASD / D-PAD", 0xECFCFF, 1);
            draw_text_shadow(fb, 76, 132, "JUMP             : Z / SPACE / CROSS", 0xECFCFF, 1);
            draw_text_shadow(fb, 76, 146, "CAST (CHARGE)    : X / J / SQUARE", 0xECFCFF, 1);
            draw_text_shadow(fb, 76, 160, "DASH / NOVA      : SHIFT / R1   |   Q / E / L1", 0xFFB042, 1);
            draw_text_shadow(fb, 76, 174, "PAUSE / MAP      : ENTER / START  |  TAB / P / SEL", 0x57E37A, 1);
            draw_text_shadow(fb, 76, 188, "USE / SAVE       : UP AT SHRINE OR PEDESTAL", 0xFFE26A, 1);
            draw_text_shadow(fb, 168, 202, "PRESS ANY KEY TO CLOSE", 0x9C94B8, 1);
        }
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 196);
        fill_rect_alpha(fb, 128, 44, 224, 178, 0x0B0814, 238);
        stroke_rect(fb, 128, 44, 224, 178, 0xFFB042);
        draw_text_shadow(fb, 196, 56, "PAUSED", 0xFFB042, 2);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 240 - room.name.len() as i32 * 3, 76, room.name, 0x7CF3FF, 1);

        let music_lbl = if self.audio.music_enabled { "MUSIC: ON" } else { "MUSIC: OFF" };
        let items = [
            "RESUME",
            "WORLD MAP",
            "RELICS & STATS",
            music_lbl,
            "RESPAWN AT SHRINE",
            "TITLE SCREEN",
        ];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 96 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 140, y - 3, 200, 14, 0xFFB042, 68);
                draw_text_shadow(fb, 148, y, ">", 0xFFF2A6, 1);
            }
            draw_text_shadow(fb, 162, y, lbl, if sel { 0xFFF7B8 } else { 0xC8D4E8 }, 1);
        }
        draw_text_shadow(fb, 144, 206, "SELECT/TAB: MAP   ENTER/Z: OK", 0x9C94B8, 1);
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 228);
        stroke_rect(fb, 28, 18, 424, 234, 0x7CF3FF);
        draw_text_shadow(fb, 42, 28, "RELICS & STATS", 0x7CF3FF, 2);
        let s = &self.world.stats;
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(
            fb,
            42,
            52,
            &format!(
                "HP {}/{}  DMG {}  CD {}  JUMPS {}  SEALS {}/3  GOLD {}  TIME {}:{:02}",
                self.world.hp,
                s.max_hp,
                s.damage,
                s.fire_cooldown,
                1 + s.air_jumps,
                self.world.seals_count(),
                self.world.gold,
                secs / 60,
                secs % 60
            ),
            0xFFE26A,
            1,
        );
        if self.world.items.is_empty() {
            draw_text_shadow(fb, 148, 118, "NO RELICS COLLECTED YET", 0x9C94B8, 1);
            draw_text_shadow(fb, 116, 134, "EXPLORE WEST CLOISTER FOR WIND BOOTS!", 0xFFB042, 1);
        } else {
            for (i, &it) in self.world.items.iter().take(10).enumerate() {
                let y = 72 + i as i32 * 16;
                draw_item_icon(fb, 42, y - 1, it);
                draw_text_shadow(fb, 58, y, it.name(), it.color(), 1);
                draw_text_shadow(fb, 198, y, it.desc(), 0xC8D4E8, 1);
            }
        }
        draw_text_shadow(fb, 152, 236, "ENTER/Z: BACK   SELECT/TAB: MAP", 0x9C94B8, 1);
    }
}

impl WorldState {
    pub fn seals_count(&self) -> u32 {
        (self.seals & 0b111).count_ones()
    }
}
