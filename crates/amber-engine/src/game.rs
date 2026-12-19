//! Amber Mage: crisp Mega Man-DNA action platformer fused with Binding of Isaac
//! stacking relic synergies, named combos, gold coins & Merchant Shop rooms,
//! telegraphed enemies, smooth directional room transitions, live rewind, and F8 overlay.

use std::collections::VecDeque;

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::items::{draw_coin_icon, draw_item_icon, ItemId, Stats, Synergy};
use crate::rooms::{
    floor_biome, generate_floor, EnemyKind, Pedestal, PedestalKind, Rng, RoomData, RoomKind,
    RoomTile, ROOM_H, ROOM_W, TILE,
};
use crate::sprites::{
    draw_gargoyle, draw_hardhat, draw_iron_sentinel, draw_mage_themed, draw_merchant,
    draw_pedestal, draw_pyro_archon, draw_slime, draw_solar_sovereign, draw_special_door, draw_urn,
    draw_wisp,
};
use crate::traits::{btn, InputState};

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 6.8;
const JUMP_VEL: f32 = -6.9;
const REWIND_CAP: usize = 600;
const TRANS_FRAMES: u8 = 14;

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
pub struct FireCoal {
    pub x: f32,
    pub y: f32,
    pub life: u16,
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

    pub fn starter_item(self) -> Option<ItemId> {
        match self {
            MageClass::Amber => None,
            MageClass::Frost => Some(ItemId::FrostPrism),
            MageClass::Storm => Some(ItemId::ChainSpark),
        }
    }

    pub fn perk_text(self) -> &'static str {
        match self {
            MageClass::Amber => "BALANCED PYROMANCER",
            MageClass::Frost => "STARTS: FROST PRISM",
            MageClass::Storm => "STARTS: CHAIN SPARK",
        }
    }

    pub fn unlock_hint(self) -> &'static str {
        match self {
            MageClass::Amber => "UNLOCKED",
            MageClass::Frost => "UNLOCK: REACH FLOOR 3",
            MageClass::Storm => "UNLOCK: BEAT FLOOR 5",
        }
    }

    pub fn is_unlocked(self, meta: &MetaSave) -> bool {
        match self {
            MageClass::Amber => true,
            MageClass::Frost => meta.best_floor >= 3,
            MageClass::Storm => meta.wins >= 1,
        }
    }

    pub fn cycle(self, dir: i32) -> MageClass {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0) as i32;
        let next = (idx + dir).rem_euclid(Self::ALL.len() as i32) as usize;
        Self::ALL[next]
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetaSave {
    pub wins: u32,
    pub runs: u32,
    pub best_floor: u32,
    pub high_score: u32,
    pub discovered_items: u32,
    pub discovered_synergies: u8,
}

impl MetaSave {
    pub fn encode(&self) -> String {
        format!(
            "v1,{},{},{},{},{},{}",
            self.wins,
            self.runs,
            self.best_floor,
            self.high_score,
            self.discovered_items,
            self.discovered_synergies
        )
    }

    pub fn decode(s: &str) -> Self {
        let parts: Vec<&str> = s.trim().split(',').collect();
        if parts.len() != 7 || parts[0] != "v1" {
            return Self::default();
        }
        Self {
            wins: parts[1].parse().unwrap_or(0),
            runs: parts[2].parse().unwrap_or(0),
            best_floor: parts[3].parse().unwrap_or(0),
            high_score: parts[4].parse().unwrap_or(0),
            discovered_items: parts[5].parse().unwrap_or(0),
            discovered_synergies: parts[6].parse().unwrap_or(0),
        }
    }

    pub fn mark_item(&mut self, item: ItemId) -> bool {
        if let Some(idx) = ItemId::ALL.iter().position(|&it| it == item) {
            let bit = 1u32 << (idx as u32);
            if (self.discovered_items & bit) == 0 {
                self.discovered_items |= bit;
                return true;
            }
        }
        false
    }

    pub fn mark_synergy(&mut self, syn: Synergy) -> bool {
        let bit = match syn {
            Synergy::ShredderStorm => 1 << 0,
            Synergy::SolarNova => 1 << 1,
            Synergy::CryoLock => 1 << 2,
            Synergy::GuidedBuzzsaw => 1 << 3,
            Synergy::BouncingInferno => 1 << 4,
            Synergy::AegisTempest => 1 << 5,
            Synergy::Thunderbolt => 1 << 6,
            Synergy::GoldenWrath => 1 << 7,
        };
        if (self.discovered_synergies & bit) == 0 {
            self.discovered_synergies |= bit;
            return true;
        }
        false
    }

    pub fn items_count(&self) -> u32 {
        self.discovered_items.count_ones()
    }

    pub fn synergies_count(&self) -> u32 {
        self.discovered_synergies.count_ones()
    }
}

#[derive(Debug, Clone)]
pub struct Transition {
    pub dx: i32, // -1 left, +1 right, 0 vertical
    pub dy: i32, // -1 up, +1 down, 0 horizontal
    pub frame: u8,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
    pub mage_class: MageClass,
    pub endless: bool,
    pub run_ticks: u32,
    pub spell_charges: u8,
    pub spell_progress: u8,
    pub room_wave: u8,
    pub boss_dps_bucket: f32,
    pub tick: u32,
    pub floor: u32,
    pub seed: u64,
    pub rng: Rng,
    pub rooms: Vec<RoomData>,
    pub cur_room: usize,
    pub px: f32,
    pub py: f32,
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
    pub revives: u8,
    pub kill_count: u32,
    pub floor_red_hit: bool,
    pub boss_intro: u8,
    pub gold: u32,
    pub score: u32,
    pub items: Vec<ItemId>,
    pub synergies: Vec<Synergy>,
    pub stats: Stats,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub dmg_pops: Vec<DamagePop>,
    pub arcs: Vec<LightningArc>,
    pub coals: Vec<FireCoal>,
    pub afterimages: Vec<(f32, f32, bool, u8)>,
    pub banner: Option<(String, String, u32, u16)>,
    pub chrono_slow: u8,
    pub hitstop: u8,
    pub shake: u8,
    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_up: bool,
    pub prev_left: bool,
    pub prev_right: bool,
    pub prev_dash: bool,
    pub prev_spell: bool,
    pub prev_start: bool,
    pub room_grace: u8,
}

pub struct AmberGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
    pub meta: MetaSave,
    pub meta_dirty: bool,
    pub selected_class: MageClass,
    rewind: VecDeque<WorldState>,
    pub show_debug: bool,
    pub fb: Vec<u32>,
    prev_room_fb: Vec<u32>,
    cur_room_fb: Vec<u32>,
    transition: Option<Transition>,
}

impl AmberGame {
    pub fn new(sample_rate: u32, seed: u64) -> Self {
        let mut g = Self {
            world: Self::init_world(Mode::Title, seed, MageClass::Amber),
            audio: ChiptuneEngine::new(sample_rate),
            meta: MetaSave::default(),
            meta_dirty: false,
            selected_class: MageClass::Amber,
            rewind: VecDeque::with_capacity(REWIND_CAP),
            show_debug: false,
            fb: vec![0; SCREEN_W * SCREEN_H],
            prev_room_fb: vec![0; SCREEN_W * SCREEN_H],
            cur_room_fb: vec![0; SCREEN_W * SCREEN_H],
            transition: None,
        };
        g.enter_room(0, 240.0, 15.0 * 16.0, None);
        g
    }

    pub fn load_meta(&mut self, encoded: &str) {
        self.meta = MetaSave::decode(encoded);
        if !self.selected_class.is_unlocked(&self.meta) {
            self.selected_class = MageClass::Amber;
        }
    }

    pub fn export_meta(&self) -> String {
        self.meta.encode()
    }

    pub fn take_meta_dirty(&mut self) -> bool {
        let d = self.meta_dirty;
        self.meta_dirty = false;
        d
    }

    pub fn restart(&mut self, seed: u64, start_playing: bool) {
        let cls = if self.selected_class.is_unlocked(&self.meta) {
            self.selected_class
        } else {
            MageClass::Amber
        };
        self.world = Self::init_world(if start_playing { Mode::Playing } else { Mode::Title }, seed, cls);
        self.rewind.clear();
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(0, 240.0, 15.0 * 16.0, None);
        if start_playing {
            self.on_run_started();
        }
    }

    fn on_run_started(&mut self) {
        self.meta.runs = self.meta.runs.saturating_add(1);
        self.meta.best_floor = self.meta.best_floor.max(1);
        self.meta_dirty = true;
        if let Some(starter) = self.world.mage_class.starter_item() {
            self.grant_item(starter);
        }
        let b = floor_biome(self.world.floor);
        self.world.banner = Some((
            format!("FLOOR 1: {}", b.name),
            "CLAIM YOUR RELIC  ·  E/Q/L1: NOVA".into(),
            self.world.mage_class.accent(),
            135,
        ));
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

    fn init_world(mode: Mode, seed: u64, mage_class: MageClass) -> WorldState {
        let mut rng = Rng::new(seed);
        let rooms = generate_floor(1, seed, &mut rng);
        let stats = Stats::from_items(&[]);
        WorldState {
            mode,
            mage_class,
            endless: false,
            run_ticks: 0,
            spell_charges: 1,
            spell_progress: 0,
            room_wave: 0,
            boss_dps_bucket: 0.0,
            tick: 0,
            floor: 1,
            seed,
            rng,
            rooms,
            cur_room: 0,
            px: 240.0,
            py: 15.0 * 16.0,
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
            revives: 0,
            kill_count: 0,
            floor_red_hit: false,
            boss_intro: 0,
            gold: 3,
            score: 0,
            items: Vec::new(),
            synergies: Vec::new(),
            stats,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            dmg_pops: Vec::new(),
            arcs: Vec::new(),
            coals: Vec::new(),
            afterimages: Vec::new(),
            banner: None,
            chrono_slow: 0,
            hitstop: 0,
            shake: 0,
            prev_a: false,
            prev_b: false,
            prev_up: false,
            prev_left: false,
            prev_right: false,
            prev_dash: false,
            prev_spell: false,
            prev_start: false,
            room_grace: 0,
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
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.afterimages.clear();
        self.world.enemies.clear();
        self.world.dmg_pops.clear();
        self.world.arcs.clear();
        self.world.coals.clear();
        self.world.room_grace = 18;
        self.world.room_wave = 0;
        self.world.boss_dps_bucket = 0.0;

        let floor_idx = (self.world.floor as i32 - 1).max(0);
        let enemy_scale = 1.68f32.powi(floor_idx);
        // Bosses scale aggressively + have boss armor so stacked synergies feel earned, never trivial!
        let boss_scale = 1.90f32.powi(floor_idx);
        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        if room.kind == RoomKind::Boss && !room.cleared {
            self.world.boss_intro = 68;
        }
        if !room.cleared {
            for (ei, sp) in room.spawns.iter().enumerate() {
                let (base_hp, is_boss) = match sp.kind {
                    EnemyKind::HardHat => (6.0, false),
                    EnemyKind::Gargoyle => (7.0, false),
                    EnemyKind::FlutterWisp => (5.0, false),
                    EnemyKind::HopSlime => (6.0, false),
                    EnemyKind::IronSentinel => (44.0, true),
                    EnemyKind::PyroArchon => (52.0, true),
                    EnemyKind::SolarSovereign => (76.0, true),
                };
                let elite_mult = if sp.is_elite { 1.75 } else { 1.0 };
                let scale = if is_boss { boss_scale } else { enemy_scale };
                let hp = (base_hp * scale * elite_mult).round().max(4.0) as i32;
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: sp.y,
                    // For floating bosses, vx holds the continuous movement phase (never teleports!)
                    vx: if matches!(sp.kind, EnemyKind::PyroArchon | EnemyKind::SolarSovereign) { 0.7 } else { 0.0 },
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    // Stagger initial timers so enemies NEVER fire simultaneously!
                    timer: (ei as u16 * 30) % 75,
                    spawn_in: 36,
                    is_elite: sp.is_elite,
                    shielded: false,
                    telegraph: false,
                    chill: 0,
                    hurt_flash: 0,
                });
            }
        }
    }

    fn spawn_wave2(&mut self, room_idx: usize) {
        let floor_idx = (self.world.floor as i32 - 1).max(0);
        let enemy_scale = 1.68f32.powi(floor_idx);
        let wave2 = self.world.rooms[room_idx].wave2_spawns.clone();
        self.world.room_wave = 1;
        for (ei, sp) in wave2.iter().enumerate() {
            let base_hp = match sp.kind {
                EnemyKind::HardHat => 6.0,
                EnemyKind::Gargoyle => 7.0,
                EnemyKind::FlutterWisp => 5.0,
                EnemyKind::HopSlime => 6.0,
                _ => 10.0,
            };
            let elite_mult = if sp.is_elite { 1.75 } else { 1.0 };
            let hp = (base_hp * enemy_scale * elite_mult).round().max(4.0) as i32;
            self.world.enemies.push(Enemy {
                kind: sp.kind,
                x: sp.x,
                y: sp.y,
                vx: 0.0,
                vy: 0.0,
                hp,
                max_hp: hp,
                alive: true,
                timer: (ei as u16 * 28) % 65,
                spawn_in: 34,
                is_elite: sp.is_elite,
                shielded: false,
                telegraph: false,
                chill: 0,
                hurt_flash: 0,
            });
        }
        self.world.dmg_pops.push(DamagePop {
            x: 240.0,
            y: 72.0,
            text: "WAVE 2!".into(),
            color: 0xFFD23F,
            life: 52,
        });
        self.audio.trigger(Sfx::DoorOpen);
    }

    fn next_floor(&mut self) {
        self.world.floor += 1;
        if self.world.floor > self.meta.best_floor {
            self.meta.best_floor = self.world.floor;
            self.meta_dirty = true;
        }
        self.world.floor_red_hit = false;
        let next_seed = self.world.seed.wrapping_add(self.world.floor as u64 * 0x9E37);
        let mut rng = Rng::new(next_seed);
        self.world.rooms = generate_floor(self.world.floor, next_seed, &mut rng);
        self.world.rng = rng;
        self.world.hp = (self.world.hp + 2).min(self.world.stats.max_hp);
        let b = floor_biome(self.world.floor);
        let tag = if self.world.endless && self.world.floor > 5 {
            format!("FLOOR {}+: {}", self.world.floor, b.name)
        } else {
            format!("FLOOR {}: {}", self.world.floor, b.name)
        };
        self.world.banner = Some((tag, b.sub.into(), b.mote_color, 150));
        self.audio.trigger(Sfx::BossWin);
        self.enter_room(0, 240.0, 15.0 * 16.0, Some((0, 1)));
    }

    pub fn grant_item(&mut self, item: ItemId) {
        if self.meta.mark_item(item) {
            self.meta_dirty = true;
        }
        self.world.items.push(item);
        let prev_max = self.world.stats.max_hp;
        self.world.stats = Stats::from_items(&self.world.items);
        if item == ItemId::VitalChalice {
            self.world.hp = self.world.stats.max_hp;
        } else if item == ItemId::IronBuckler {
            self.world.soul_hp = (self.world.soul_hp + 2).min(6);
        } else if item == ItemId::PhoenixFeather {
            self.world.revives = self.world.revives.saturating_add(1);
        } else if item == ItemId::GlassLantern {
            self.world.hp = self.world.hp.min(self.world.stats.max_hp).max(1);
        } else if self.world.stats.max_hp > prev_max {
            self.world.hp = (self.world.hp + (self.world.stats.max_hp - prev_max))
                .min(self.world.stats.max_hp);
        }
        self.world.score += 150;

        // Detect newly unlocked named BOI-style synergies!
        let new_syns = Synergy::detect_all(&self.world.items);
        let unlocked = new_syns
            .iter()
            .copied()
            .find(|s| !self.world.synergies.contains(s));
        for &s in &new_syns {
            if self.meta.mark_synergy(s) {
                self.meta_dirty = true;
            }
        }
        self.world.synergies = new_syns;

        if let Some(syn) = unlocked {
            self.world.banner = Some((
                format!("SYNERGY: {}", syn.name()),
                syn.desc().into(),
                syn.color(),
                180,
            ));
            self.audio.trigger(Sfx::BossWin);
            self.spawn_burst(self.world.px, self.world.py - 14.0, syn.color(), 24);
        } else {
            self.world.banner = Some((item.name().into(), item.desc().into(), item.color(), 140));
            self.audio.trigger(Sfx::ItemGet);
            self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 16);
        }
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
            if d2 <= 115.0 * 115.0 {
                cleared_pts.push((p.x, p.y));
                false
            } else {
                true
            }
        });
        for (bx, by) in cleared_pts {
            self.spawn_burst(bx, by, 0xFFF2A6, 4);
        }

        let dmg = 4 + self.world.floor as i32;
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
                frost: self.world.mage_class == MageClass::Frost,
                cluster: 0,
                homing: 0,
                charged: true,
                life: 36,
                hit_ids: Vec::new(),
            });
        }
        self.spawn_burst(px, py, 0xFFD23F, 22);
        self.world.banner = Some((
            "SOLAR NOVA!".into(),
            "BULLETS PURGED  ·  TIME SLOWED".into(),
            0xFFF2A6,
            58,
        ));
        self.audio.trigger(Sfx::ActiveSpell);
    }

    fn record_high_score(&mut self) {
        if self.world.score > self.meta.high_score {
            self.meta.high_score = self.world.score;
            self.meta_dirty = true;
        }
        if self.world.floor > self.meta.best_floor {
            self.meta.best_floor = self.world.floor;
            self.meta_dirty = true;
        }
    }

    pub fn step_frame(&mut self, input: InputState, dash_pressed: bool, spell_pressed: bool) -> Vec<i16> {
        let floor_now = self.world.floor;
        // Freeze gameplay cleanly during the snappy 14-frame room slide transition!
        if let Some(ref mut tr) = self.transition {
            tr.frame += 1;
            if tr.frame >= TRANS_FRAMES {
                self.transition = None;
            }
            return self.audio.step_frame_stereo_floor(true, false, floor_now);
        }

        // Dramatic Isaac-style Boss VS splash card before battle starts!
        if self.world.boss_intro > 0 {
            self.world.boss_intro -= 1;
            self.world.tick = self.world.tick.wrapping_add(1);
            return self.audio.step_frame_stereo_floor(true, true, floor_now);
        }

        let p1 = input.p1;
        let a_now = (p1 & btn::A) != 0;
        let b_now = (p1 & btn::B) != 0;
        let up_now = (p1 & btn::UP) != 0;
        let down_now = (p1 & btn::DOWN) != 0;
        let left_now = (p1 & btn::LEFT) != 0;
        let right_now = (p1 & btn::RIGHT) != 0;
        let start_now = (p1 & btn::START) != 0;
        let a_edge = a_now && !self.world.prev_a;
        let up_edge = up_now && !self.world.prev_up;
        let left_edge = left_now && !self.world.prev_left;
        let right_edge = right_now && !self.world.prev_right;
        let dash_edge = dash_pressed && !self.world.prev_dash;
        let spell_edge = spell_pressed && !self.world.prev_spell;
        let start_edge = start_now && !self.world.prev_start;
        self.world.prev_a = a_now;
        self.world.prev_b = b_now;
        self.world.prev_up = up_now;
        self.world.prev_left = left_now;
        self.world.prev_right = right_now;
        self.world.prev_dash = dash_pressed;
        self.world.prev_spell = spell_pressed;
        self.world.prev_start = start_now;

        let in_boss = self.world.rooms[self.world.cur_room].kind == RoomKind::Boss
            && !self.world.rooms[self.world.cur_room].cleared;

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if left_edge {
                    self.selected_class = self.selected_class.cycle(-1);
                    self.audio.trigger(Sfx::Pickup);
                } else if right_edge {
                    self.selected_class = self.selected_class.cycle(1);
                    self.audio.trigger(Sfx::Pickup);
                }
                if a_edge || b_now || start_edge {
                    if self.selected_class.is_unlocked(&self.meta) {
                        self.world.mage_class = self.selected_class;
                        self.world.mode = Mode::Playing;
                        self.on_run_started();
                        self.audio.trigger(Sfx::Pickup);
                    } else {
                        self.audio.trigger(Sfx::Deflect);
                    }
                }
                return self.audio.step_frame_stereo_floor(false, false, floor_now);
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if start_edge || a_edge {
                    let next_seed = self.world.seed.wrapping_add(self.world.tick as u64 + 13);
                    self.restart(next_seed, true);
                }
                return self.audio.step_frame_stereo_floor(false, false, floor_now);
            }
            Mode::Won => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if up_edge {
                    self.world.endless = true;
                    self.world.mode = Mode::Playing;
                    self.next_floor();
                } else if start_edge || a_edge {
                    let next_seed = self.world.seed.wrapping_add(self.world.tick as u64 + 29);
                    self.restart(next_seed, true);
                }
                return self.audio.step_frame_stereo_floor(false, false, floor_now);
            }
            Mode::Playing => {}
        }

        if self.rewind.len() >= REWIND_CAP {
            self.rewind.pop_front();
        }
        self.rewind.push_back(self.world.clone());

        self.world.tick = self.world.tick.wrapping_add(1);
        self.world.run_ticks = self.world.run_ticks.wrapping_add(1);
        self.world.room_grace = self.world.room_grace.saturating_sub(1);
        self.world.boss_dps_bucket = (self.world.boss_dps_bucket - 0.14 - self.world.floor as f32 * 0.04).max(0.0);
        if self.world.chrono_slow > 0 { self.world.chrono_slow -= 1; }
        if self.world.shake > 0 { self.world.shake -= 1; }
        if let Some((_, _, _, ref mut f)) = self.world.banner {
            if *f > 1 { *f -= 1; } else { self.world.banner = None; }
        }
        if self.world.hitstop > 0 {
            self.world.hitstop -= 1;
            self.update_particles();
            return self.audio.step_frame_stereo_floor(true, in_boss, floor_now);
        }

        if spell_edge && self.world.spell_charges > 0 {
            self.cast_active_spell();
        }

        if self.world.hurt_timer > 0 { self.world.hurt_timer -= 1; }
        if self.world.cast_anim > 0 { self.world.cast_anim -= 1; }
        if self.world.fire_cd > 0 { self.world.fire_cd -= 1; }
        if self.world.dash_cd > 0 { self.world.dash_cd -= 1; }
        if self.world.on_ground {
            self.world.coyote = 5;
            self.world.air_jumps_left = self.world.stats.air_jumps;
        } else if self.world.coyote > 0 {
            self.world.coyote -= 1;
        }
        if a_edge { self.world.jump_buf = 5; } else if self.world.jump_buf > 0 { self.world.jump_buf -= 1; }

        let left = (p1 & btn::LEFT) != 0;
        let right = (p1 & btn::RIGHT) != 0;

        // Snappy Arcade Dash (scaled by SwiftMantle + leaves fire coals with EmberDash!)
        if dash_edge && self.world.dash_timer == 0 && self.world.dash_cd == 0 {
            if right { self.world.facing_right = true; }
            if left { self.world.facing_right = false; }
            self.world.dash_timer = 9;
            self.world.dash_cd = self.world.stats.dash_cd;
            self.world.vy = 0.0;
            self.audio.trigger(Sfx::Dash);
        }

        // Stop-on-a-dime Mega Man movement (scaled by SwiftMantle!)
        if self.world.dash_timer > 0 {
            self.world.dash_timer -= 1;
            self.world.vx = if self.world.facing_right { 5.4 } else { -5.4 };
            self.world.vy = 0.0;
            if self.world.tick % 2 == 0 {
                self.world.afterimages.push((self.world.px, self.world.py, self.world.facing_right, 8));
                if self.world.stats.ember_dash > 0 {
                    self.world.coals.push(FireCoal {
                        x: self.world.px,
                        y: self.world.py - 4.0,
                        life: 90 + self.world.stats.ember_dash as u16 * 30,
                    });
                }
            }
        } else if right && !left {
            self.world.facing_right = true;
            self.world.vx = self.world.stats.move_speed;
        } else if left && !right {
            self.world.facing_right = false;
            self.world.vx = -self.world.stats.move_speed;
        } else {
            self.world.vx = 0.0;
        }

        // Jump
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

        // Auto-fire ALWAYS runs smoothly — Sunfire Core auto-charges alongside it with ZERO DPS loss!
        if b_now && self.world.fire_cd == 0 {
            self.fire_volley(left, right, up_now, down_now, false);
        }
        if self.world.stats.sunfire_level > 0 {
            if b_now {
                self.world.charge_ticks = self.world.charge_ticks.saturating_add(1);
                if self.world.charge_ticks >= 68 {
                    self.world.charge_ticks = 0;
                    self.fire_volley(left, right, up_now, down_now, true);
                }
            } else if self.world.charge_ticks > 0 {
                self.world.charge_ticks = self.world.charge_ticks.saturating_sub(2);
            }
        } else {
            self.world.charge_ticks = 0;
        }

        // Move & collide cleanly
        let hw = 6.0;
        let h = 22.0;
        self.world.px += self.world.vx;
        self.resolve_x(hw, h);
        let prev_y = self.world.py;
        self.world.py += self.world.vy;
        self.world.on_ground = false;
        self.resolve_y(hw, h, prev_y, down_now);

        // Check doors (cleared rooms only)
        if self.world.rooms[self.world.cur_room].cleared && self.world.room_grace == 0 {
            self.check_doors(down_now);
        }

        // ALL Pedestals (Starter, Treasure, Boss drop, Shop, Sun Altar) require pressing UP to confirm!
        let mut claimed = None;
        for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter().enumerate() {
            if !p.taken && (self.world.px - p.x).abs() < 20.0 && (self.world.py - p.y).abs() < 30.0 {
                if !up_edge {
                    continue;
                }
                match p.kind {
                    PedestalKind::AltarDeal(_) => {
                        if self.world.hp > 2 {
                            claimed = Some((i, p.kind, 0));
                            break;
                        }
                    }
                    _ if p.price == 0 => {
                        claimed = Some((i, p.kind, 0));
                        break;
                    }
                    _ if self.world.gold >= p.price => {
                        claimed = Some((i, p.kind, p.price));
                        break;
                    }
                    _ => {}
                }
            }
        }
        if let Some((idx, kind, cost)) = claimed {
            let is_treasure = self.world.rooms[self.world.cur_room].kind == RoomKind::Treasure;
            for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter_mut().enumerate() {
                if i == idx || is_treasure {
                    p.taken = true;
                }
            }
            self.world.gold = self.world.gold.saturating_sub(cost);
            match kind {
                PedestalKind::Relic(it) => self.grant_item(it),
                PedestalKind::AltarDeal(it) => {
                    self.world.hp = (self.world.hp - 2).max(1);
                    self.grant_item(it);
                }
                PedestalKind::HeartPotion => {
                    self.world.hp = (self.world.hp + 4).min(self.world.stats.max_hp);
                    self.world.banner = Some(("HEART POTION".into(), "+4 HP RESTORED".into(), 0xFF5A8A, 90));
                    self.audio.trigger(Sfx::ItemGet);
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFF5A8A, 12);
                }
                PedestalKind::SoulOrb => {
                    self.world.soul_hp = (self.world.soul_hp + 2).min(6);
                    self.world.banner = Some(("SOUL SHIELD".into(), "+2 ARCANE SHIELDS".into(), 0x5CEBFF, 95));
                    self.audio.trigger(Sfx::ItemGet);
                    self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 12);
                }
            }
        }

        // Dash straight through breakable Arcane Urns!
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

        // Floor exit portal after boss defeat — requires pressing UP to confirm!
        if self.world.rooms[self.world.cur_room].floor_portal
            && up_edge
            && (self.world.px - 240.0).abs() < 22.0
            && (self.world.py - 240.0).abs() < 36.0
        {
            self.next_floor();
            return self.audio.step_frame_stereo_floor(true, false, self.world.floor);
        }

        self.update_shield_orbs();
        self.update_coals();
        self.update_enemies(hw, h);
        self.update_projectiles();
        self.update_pickups();
        self.update_particles();
        self.world.arcs.retain_mut(|a| if a.life > 1 { a.life -= 1; true } else { false });
        self.world.dmg_pops.retain_mut(|d| {
            d.y -= 0.45;
            if d.life > 1 { d.life -= 1; true } else { false }
        });

        self.world.afterimages.retain_mut(|a| {
            if a.3 > 1 { a.3 -= 1; true } else { false }
        });

        // Clear room check (triggers Wave 2 first if this room has a reinforcement wave!)
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            if self.world.room_wave == 0 && !self.world.rooms[cur].wave2_spawns.is_empty() {
                self.spawn_wave2(cur);
                return self.audio.step_frame_stereo_floor(true, in_boss, self.world.floor);
            }
            self.world.rooms[cur].cleared = true;
            // Charge Active Spell slowly (1 pip every 3 cleared rooms, max 3) so Nova is a clutch button!
            self.world.spell_progress = self.world.spell_progress.saturating_add(1);
            if self.world.spell_progress >= 3 {
                self.world.spell_progress = 0;
                self.world.spell_charges = (self.world.spell_charges + 1).min(3);
            }
            if self.world.rooms[cur].kind == RoomKind::Boss {
                self.world.rooms[cur].floor_portal = true;
                self.world.score += 1000 * self.world.floor;
                self.record_high_score();
                if self.world.stats.void_siphon > 0 {
                    self.world.soul_hp = (self.world.soul_hp + self.world.stats.void_siphon as i32 * 2).min(6);
                }
                // Clearing Floor 5 Solar Sovereign completes the 5-floor campaign!
                if self.world.floor >= 5 && !self.world.endless {
                    self.meta.wins = self.meta.wins.saturating_add(1);
                    self.meta_dirty = true;
                    self.world.mode = Mode::Won;
                    self.audio.trigger(Sfx::BossWin);
                    self.spawn_burst(self.world.px, self.world.py - 16.0, 0xFFD23F, 36);
                    return self.audio.step_frame_stereo_floor(false, false, self.world.floor);
                }
                let bonus = ItemId::ALL[self.world.rng.range(ItemId::ALL.len())];
                self.world.rooms[cur].pedestals.push(Pedestal {
                    kind: PedestalKind::Relic(bonus),
                    x: 156.0,
                    y: 15.0 * 16.0,
                    price: 0,
                    taken: false,
                });
                // Isaac-style Sun Altar Devil Deal if you beat the floor without taking Vital HP damage!
                if !self.world.floor_red_hit {
                    let deal = ItemId::ALL[self.world.rng.range(ItemId::ALL.len())];
                    self.world.rooms[cur].pedestals.push(Pedestal {
                        kind: PedestalKind::AltarDeal(deal),
                        x: 324.0,
                        y: 15.0 * 16.0,
                        price: 0,
                        taken: false,
                    });
                    self.world.banner = Some((
                        "SUN ALTAR OPENED!".into(),
                        "NO-HIT DEAL: TRADE 2 HP -> RELIC".into(),
                        0xFF6B6B,
                        200,
                    ));
                } else {
                    self.world.banner = Some((
                        "BOSS DEFEATED!".into(),
                        "CLAIM RELIC -> ENTER PORTAL".into(),
                        0xFFD23F,
                        180,
                    ));
                }
                self.audio.trigger(Sfx::BossWin);
            } else {
                self.audio.trigger(Sfx::DoorOpen);
                // Tighter room-clear drops: 50% coin, 15% heart, 35% none (shops & dodging matter!)
                let roll = self.world.rng.range(100);
                if roll < 65 {
                    self.world.pickups.push(Pickup {
                        kind: if roll < 15 { PickupKind::Heart } else { PickupKind::Coin },
                        x: 240.0,
                        y: 180.0,
                        vx: 0.0,
                        vy: -2.4,
                        life: 600,
                    });
                }
            }
        }

        self.audio.step_frame_stereo_floor(true, in_boss, self.world.floor)
    }

    fn fire_volley(&mut self, left: bool, right: bool, up: bool, down: bool, charged: bool) {
        let s = self.world.stats.clone();
        let shredder = self.has_synergy(Synergy::ShredderStorm);
        let guided = self.has_synergy(Synergy::GuidedBuzzsaw);

        self.world.fire_cd = if charged {
            10
        } else if shredder {
            s.fire_cooldown.saturating_sub(1).max(8)
        } else {
            s.fire_cooldown.max(8)
        };
        self.world.cast_anim = 7;

        let mut ax: f32 = if right { 1.0 } else if left { -1.0 } else if self.world.facing_right { 1.0 } else { -1.0 };
        let mut ay: f32 = 0.0;
        if s.sawblade {
            ay = if up { -1.0 } else if down { 1.0 } else { 0.0 };
            if (up || down) && !left && !right {
                ax = 0.0;
            }
        }
        let len = (ax * ax + ay * ay).sqrt().max(1.0);
        let base_ang = (ay / len).atan2(ax / len);

        let count = if shredder {
            (5 + s.extra_shots.saturating_sub(2) as usize).min(9)
        } else {
            1 + s.extra_shots as usize
        };
        let spread = if shredder { 0.14 } else { 0.17 };
        let gold_bonus = if s.gilded_level > 0 {
            let cap = if self.has_synergy(Synergy::GoldenWrath) { 5 } else { 3 } * s.gilded_level as i32;
            ((self.world.gold / 15) as i32 * s.gilded_level as i32).min(cap)
        } else {
            0
        };
        let sun_bonus = if charged { 2 + s.sunfire_level as i32 * 2 } else { 0 };
        // Real Isaac-style multishot tradeoff: spread shots dominate rooms without 5x boss-melting!
        let raw_dmg = s.damage + gold_bonus + sun_bonus;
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
        } else if s.sawblade {
            0xE0F0FF
        } else if s.frost_level > 0 {
            0x6CE4FF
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
                pierce: s.pierce + if charged { 4 } else { 0 },
                sawblade: s.sawblade,
                frost: s.frost_level > 0,
                cluster: s.cluster_level,
                homing: s.homing_level + if guided { 2 } else { 0 },
                charged,
                life: 78,
                hit_ids: Vec::new(),
            });
        }

        // Mirror Shard: bonus rear bolt!
        if s.mirror_shot {
            let ang = base_ang + std::f32::consts::PI;
            self.world.projectiles.push(Projectile {
                x: self.world.px + ang.cos() * 10.0, y: self.world.py - 14.0,
                vx: ang.cos() * spd, vy: ang.sin() * spd,
                damage: dmg, size, color: 0xE6D8FF, friendly: true,
                bounces: s.bounces, pierce: s.pierce, sawblade: s.sawblade,
                frost: s.frost_level > 0, cluster: s.cluster_level,
                homing: s.homing_level, charged: false, life: 68, hit_ids: Vec::new(),
            });
        }

        // Arcane Bloom (Mythic): 4-way cross volley!
        if s.arcane_bloom {
            for k in 1..=3 {
                let ang = base_ang + k as f32 * std::f32::consts::FRAC_PI_2;
                self.world.projectiles.push(Projectile {
                    x: self.world.px + ang.cos() * 10.0, y: self.world.py - 14.0 + ang.sin() * 6.0,
                    vx: ang.cos() * spd, vy: ang.sin() * spd,
                    damage: dmg, size: (size - 1).max(3), color: 0xFF9CF0, friendly: true,
                    bounces: s.bounces, pierce: s.pierce, sawblade: s.sawblade,
                    frost: s.frost_level > 0, cluster: s.cluster_level,
                    homing: s.homing_level, charged: false, life: 62, hit_ids: Vec::new(),
                });
            }
        }

        if s.storm_sparks > 0 {
            let dir = if self.world.facing_right { 1.0 } else { -1.0 };
            for k in 0..s.storm_sparks {
                self.world.projectiles.push(Projectile {
                    x: self.world.px + dir * (12.0 + k as f32 * 6.0),
                    y: self.world.py - 10.0,
                    vx: dir * (1.8 + k as f32 * 0.8),
                    vy: -2.4 - k as f32 * 0.6,
                    damage: (s.damage / 2).max(1),
                    size: 3,
                    color: 0x7CF3FF,
                    friendly: true,
                    bounces: 0,
                    pierce: 0,
                    sawblade: false,
                    frost: s.frost_level > 0,
                    cluster: 0,
                    homing: 0,
                    charged: false,
                    life: 36,
                    hit_ids: Vec::new(),
                });
            }
        }

        if s.chrono_level > 0 && self.world.tick % 40 < 12 {
            let cryo_bonus = if self.has_synergy(Synergy::CryoLock) { 60 } else { 0 };
            self.world.chrono_slow = (38 + s.chrono_level as u16 * 22 + cryo_bonus).min(180) as u8;
        }

        self.audio.trigger(if charged { Sfx::ChargeRelease } else { Sfx::Cast });
    }

    fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let room = &self.world.rooms[self.world.cur_room];
        if tx < 0 || ty < 0 || tx >= ROOM_W as i32 || ty >= ROOM_H as i32 {
            return RoomTile::Solid;
        }
        if !room.cleared {
            if tx == 0 && (11..=14).contains(&ty) && room.door_l { return RoomTile::Solid; }
            if tx == ROOM_W as i32 - 1 && (11..=14).contains(&ty) && room.door_r { return RoomTile::Solid; }
            if ty <= 1 && (13..=16).contains(&tx) && room.door_u { return RoomTile::Solid; }
            if ty >= 15 && (13..=16).contains(&tx) && room.door_d { return RoomTile::Solid; }
        }
        room.tiles[ty as usize * ROOM_W + tx as usize]
    }

    fn resolve_x(&mut self, hw: f32, h: f32) {
        let min_ty = ((self.world.py - h + 2.0) / TILE as f32).floor() as i32;
        let max_ty = ((self.world.py - 2.0) / TILE as f32).floor() as i32;
        let room = &self.world.rooms[self.world.cur_room];
        if self.world.vx > 0.0 {
            let tx = ((self.world.px + hw) / TILE as f32).floor() as i32;
            if tx >= ROOM_W as i32 && room.cleared && room.door_r { return; }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid {
                    self.world.px = tx as f32 * TILE as f32 - hw;
                    self.world.vx = 0.0;
                    break;
                }
            }
        } else if self.world.vx < 0.0 {
            let tx = ((self.world.px - hw) / TILE as f32).floor() as i32;
            if tx < 0 && room.cleared && room.door_l { return; }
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
        let room_cleared = self.world.rooms[self.world.cur_room].cleared;
        if self.world.vy >= 0.0 {
            let ty = (self.world.py / TILE as f32).floor() as i32;
            for tx in min_tx..=max_tx {
                let t = self.tile_at(tx, ty);
                if t == RoomTile::Spike && self.world.dash_timer == 0 {
                    self.hurt_player();
                }
                let is_bottom_door_grate = room_cleared
                    && self.world.rooms[self.world.cur_room].door_d
                    && ty == 15
                    && (13..=16).contains(&tx);
                let allow_drop = drop_through && (!is_bottom_door_grate || room_cleared);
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
        let roll = self.world.rng.range(100);
        if roll < 55 {
            self.world.pickups.push(Pickup {
                kind: PickupKind::Coin,
                x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600,
            });
        } else if roll < 78 {
            self.world.pickups.push(Pickup {
                kind: PickupKind::Heart,
                x: ux, y: uy - 6.0, vx: 0.0, vy: -2.4, life: 600,
            });
        } else if roll < 88 {
            self.world.soul_hp = (self.world.soul_hp + 1).min(6);
            self.world.dmg_pops.push(DamagePop {
                x: ux, y: uy - 22.0, text: "+SHIELD".into(), color: 0x5CEBFF, life: 42,
            });
        }
    }

    fn door_dest_kind(&self, dx: i32, dy: i32) -> RoomKind {
        let cur = &self.world.rooms[self.world.cur_room];
        let nx = cur.gx + dx;
        let ny = cur.gy + dy;
        self.world
            .rooms
            .iter()
            .find(|r| r.gx == nx && r.gy == ny)
            .map(|r| r.kind)
            .unwrap_or(RoomKind::Combat)
    }

    fn check_doors(&mut self, down_held: bool) {
        let cur = self.world.cur_room;
        let (gx, gy) = (self.world.rooms[cur].gx, self.world.rooms[cur].gy);
        let in_door_x = self.world.px >= 13.0 * 16.0 - 4.0 && self.world.px <= 17.0 * 16.0 + 4.0;
        let target = if self.world.px < 4.0 && self.world.rooms[cur].door_l {
            Some((gx - 1, gy, SCREEN_W as f32 - 30.0, 15.0 * 16.0, (-1, 0)))
        } else if self.world.px > SCREEN_W as f32 - 4.0 && self.world.rooms[cur].door_r {
            Some((gx + 1, gy, 30.0, 15.0 * 16.0, (1, 0)))
        } else if self.world.py < 24.0 && self.world.rooms[cur].door_u && in_door_x {
            Some((gx, gy - 1, 240.0, 14.5 * 16.0, (0, -1)))
        } else if self.world.rooms[cur].door_d
            && in_door_x
            && (self.world.py > 246.0 || (down_held && self.world.py >= 238.0))
        {
            Some((gx, gy + 1, 240.0, 44.0, (0, 1)))
        } else {
            None
        };
        if let Some((nx, ny, sx, sy, tdir)) = target {
            if let Some(idx) = self.world.rooms.iter().position(|r| r.gx == nx && r.gy == ny) {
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
        let aegis_tempest = self.has_synergy(Synergy::AegisTempest);
        let mut sparks = Vec::new();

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
            if aegis_tempest && self.world.tick % 50 == (i as u32 * 12) % 50 {
                sparks.push(Projectile {
                    x: ox, y: oy, vx: ang.cos() * 1.4, vy: -2.8,
                    damage: 1, size: 3, color: 0x7CF3FF, friendly: true,
                    bounces: 0, pierce: 0, sawblade: false, frost: false,
                    cluster: 0, homing: 0, charged: false, life: 34, hit_ids: Vec::new(),
                });
            }
        }
        self.world.projectiles.extend(sparks);
        for ei in hit_enemies {
            self.damage_enemy(ei, 1, false);
        }
    }

    fn update_coals(&mut self) {
        if self.world.coals.is_empty() { return; }
        let mut hits = Vec::new();
        let tick = self.world.tick;
        let dmg = self.world.stats.ember_dash.max(1) as i32;
        self.world.coals.retain_mut(|c| {
            if c.life <= 1 { return false; }
            c.life -= 1;
            if tick % 18 == 0 {
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if e.alive && e.spawn_in == 0 && (e.x - c.x).abs() < 16.0 && (e.y - c.y).abs() < 20.0 {
                        hits.push(ei);
                    }
                }
            }
            true
        });
        for ei in hits {
            self.damage_enemy(ei, dmg, false);
        }
    }

    fn update_enemies(&mut self, hw: f32, h: f32) {
        let slow_mult = if self.world.chrono_slow > 0 {
            if self.has_synergy(Synergy::CryoLock) { 0.25 } else { 0.42 }
        } else {
            1.0
        };
        let cryo_lock = self.has_synergy(Synergy::CryoLock);
        // Escalating enemy bullet speed from Floor 1 -> Floor 5+!
        let b_spd_base = (1.85 + (self.world.floor as f32 - 1.0) * 0.28).min(3.85);
        let px = self.world.px;
        let py = self.world.py;
        let mut shots = Vec::new();
        let mut hurt = false;

        for e in &mut self.world.enemies {
            if !e.alive { continue; }
            if e.spawn_in > 0 {
                e.spawn_in -= 1;
                continue;
            }
            if e.hurt_flash > 0 { e.hurt_flash -= 1; }
            if e.chill > 0 { e.chill -= 1; }
            let is_boss = matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign);
            let elite_spd = if e.is_elite { 1.28 } else { 1.0 };
            let enrage = is_boss && e.hp <= e.max_hp / 2;
            let raw_slow: f32 = slow_mult * if e.chill > 0 { if cryo_lock { 0.30 } else { 0.52 } } else { 1.0 };
            // Bosses resist permanent Frost/Chrono freeze (never slower than 0.68x!)
            let eff_slow = if is_boss { raw_slow.max(0.68) } else { raw_slow };
            let spd = eff_slow * elite_spd * if enrage { 1.35 } else { 1.0 };
            e.telegraph = false;

            match e.kind {
                EnemyKind::HardHat => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    let cycle = e.timer % 140;
                    e.shielded = cycle < 48;
                    e.telegraph = (64..88).contains(&cycle);
                    if !e.shielded {
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        e.x = (e.x + dir * 0.52 * spd).clamp(32.0, SCREEN_W as f32 - 32.0);
                        if cycle == 88 {
                            for dy in [-0.30f32, 0.0, 0.30] {
                                shots.push(Projectile {
                                    x: e.x + dir * 8.0, y: e.y - 9.0,
                                    vx: dir * b_spd_base, vy: dy * b_spd_base * 0.9,
                                    damage: 1, size: 5, color: 0xFF3377, friendly: false,
                                    bounces: 0, pierce: 0, sawblade: false, frost: false,
                                    cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
                EnemyKind::Gargoyle => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    e.telegraph = (74..104).contains(&e.timer);
                    if e.timer >= 104 {
                        e.timer = 0;
                        let dx = px - e.x;
                        let dy = (py - 11.0) - (e.y - 12.0);
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        let s = b_spd_base * 1.15;
                        shots.push(Projectile {
                            x: e.x, y: e.y - 12.0,
                            vx: (dx / len) * s, vy: (dy / len) * s,
                            damage: 1, size: 5, color: 0xFF3377, friendly: false,
                            bounces: 0, pierce: 0, sawblade: false, frost: false,
                            cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
                        });
                    }
                }
                EnemyKind::FlutterWisp => {
                    e.timer = e.timer.wrapping_add(1);
                    let dx = px - e.x;
                    let dy = (py - 20.0) - e.y;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    // Gentle readable bob-pause drift
                    let pause = if (e.timer % 90) < 20 { 0.25 } else { 1.0 };
                    e.x += (dx / len) * 0.65 * spd * pause;
                    e.y += (dy / len) * 0.45 * spd * pause + (e.timer as f32 * 0.1).sin() * 0.35;
                }
                EnemyKind::HopSlime => {
                    e.timer = e.timer.wrapping_add(if e.is_elite { 2 } else { 1 });
                    if e.y >= 15.0 * 16.0 - 0.1 {
                        let wait = e.timer % 68;
                        e.telegraph = (38..67).contains(&wait);
                        if wait >= 66 {
                            let dir = if px < e.x { -1.0 } else { 1.0 };
                            e.vx = dir * 1.40 * elite_spd;
                            e.vy = -4.6;
                        }
                    } else {
                        e.vy += 0.24 * spd;
                    }
                    e.x = (e.x + e.vx * spd).clamp(28.0, SCREEN_W as f32 - 28.0);
                    e.y += e.vy * spd;
                    if e.y >= 15.0 * 16.0 {
                        e.y = 15.0 * 16.0;
                        e.vy = 0.0;
                        e.vx = 0.0;
                    }
                }
                EnemyKind::IronSentinel => {
                    e.timer = e.timer.wrapping_add(if enrage { 2 } else { 1 });
                    let dir = if px < e.x { -1.0 } else { 1.0 };
                    let cyc = e.timer % 110;
                    e.telegraph = (18..34).contains(&cyc) || (56..76).contains(&cyc);
                    e.vy += 0.28 * spd;
                    e.y += e.vy * spd;
                    e.x = (e.x + e.vx * spd).clamp(40.0, SCREEN_W as f32 - 40.0);
                    if e.y >= 15.0 * 16.0 {
                        e.y = 15.0 * 16.0;
                        e.vy = 0.0;
                        e.vx *= 0.85;
                    }
                    if cyc == 34 {
                        e.vy = -6.5;
                        e.vx = dir * if enrage { 3.1 } else { 2.5 };
                    } else if cyc == 76 {
                        let ang = ((py - 12.0) - (e.y - 22.0)).atan2(px - e.x);
                        let bs = (b_spd_base * 1.25).min(3.4);
                        let spread: &[f32] = if enrage { &[-0.45, -0.22, 0.0, 0.22, 0.45] } else { &[-0.28, 0.0, 0.28] };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x, y: e.y - 22.0,
                                vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                damage: 1, size: 6, color: 0xFF3377, friendly: false,
                                bounces: 0, pierce: 0, sawblade: false, frost: false,
                                cluster: 0, homing: 0, charged: false, life: 190, hit_ids: Vec::new(),
                            });
                        }
                    }
                }
                EnemyKind::PyroArchon => {
                    e.timer = e.timer.wrapping_add(1);
                    let cyc = e.timer % if enrage { 78 } else { 116 };
                    e.telegraph = cyc + 20 >= if enrage { 78 } else { 116 };
                    // Smooth phase accumulator in `e.vx`: ZERO teleporting when chill/chrono/enrage toggles!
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
                                bounces: 0, pierce: 0, sawblade: false, frost: false,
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
                    // Smooth phase accumulator in `e.vx`: ZERO teleporting under slow/enrage!
                    e.vx += 0.020 * spd;
                    e.x = 240.0 + e.vx.sin() * 140.0;
                    e.y = 104.0 + (e.vx * 1.5).sin() * 20.0;
                    if cyc == 0 {
                        let bs = (b_spd_base * 1.15).min(3.3);
                        if wave == 0 {
                            let ang = ((py - 12.0) - e.y).atan2(px - e.x);
                            let n = if enrage { 7 } else { 5 };
                            for i in 0..n {
                                let off = (i as f32 - (n as f32 - 1.0) * 0.5) * 0.22;
                                shots.push(Projectile {
                                    x: e.x, y: e.y,
                                    vx: (ang + off).cos() * bs, vy: (ang + off).sin() * bs,
                                    damage: 1, size: 6, color: 0xFFD23F, friendly: false,
                                    bounces: 0, pierce: 0, sawblade: false, frost: false,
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
                                    bounces: 0, pierce: 0, sawblade: false, frost: false,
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
                hurt = true;
            }
        }

        self.world.projectiles.extend(shots);
        if hurt { self.hurt_player(); }
    }

    fn update_projectiles(&mut self) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.40 } else { 1.0 };
        let bounce_inf = self.has_synergy(Synergy::BouncingInferno);
        let solar_nova = self.has_synergy(Synergy::SolarNova);
        let mut alive = Vec::with_capacity(self.world.projectiles.len());
        let mut spawns = Vec::new();
        let mut hits: Vec<(usize, i32, bool)> = Vec::new();
        let mut deflected = false;
        let mut hurt = false;
        let mut broken_urns = Vec::new();
        let mut deflect_pops = Vec::new();

        let projs = std::mem::take(&mut self.world.projectiles);
        for mut pr in projs {
            if pr.life == 0 { continue; }
            pr.life -= 1;

            if pr.friendly && pr.homing > 0 {
                let mut best: Option<(f32, f32, f32)> = None;
                for e in &self.world.enemies {
                    if !e.alive || e.spawn_in > 0 { continue; }
                    let ey = if e.kind == EnemyKind::FlutterWisp { e.y } else { e.y - 10.0 };
                    let dx = e.x - pr.x;
                    let dy = ey - pr.y;
                    let d2 = dx * dx + dy * dy;
                    if best.map_or(true, |(bd, _, _)| d2 < bd) { best = Some((d2, dx, dy)); }
                }
                if let Some((d2, dx, dy)) = best {
                    if d2 > 4.0 {
                        let d = d2.sqrt();
                        let steer = 0.25 * pr.homing as f32;
                        let spd = (pr.vx * pr.vx + pr.vy * pr.vy).sqrt().max(3.0);
                        pr.vx += (dx / d) * steer;
                        pr.vy += (dy / d) * steer;
                        let n = (pr.vx * pr.vx + pr.vy * pr.vy).sqrt().max(0.1);
                        pr.vx = (pr.vx / n) * spd;
                        pr.vy = (pr.vy / n) * spd;
                    }
                }
            }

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
                if pr.friendly && pr.bounces > 0 {
                    pr.bounces -= 1;
                    if hit_x { pr.vx = -pr.vx; }
                    if hit_y { pr.vy = -pr.vy; }
                    if bounce_inf {
                        Self::spawn_cluster(&mut spawns, pr.x, pr.y, pr.damage, 1, false);
                    }
                } else {
                    if pr.friendly && (pr.cluster > 0 || (pr.charged && solar_nova)) {
                        Self::spawn_cluster(&mut spawns, pr.x, pr.y, pr.damage, pr.cluster, pr.charged && solar_nova);
                    }
                    continue;
                }
            } else {
                pr.x = nx;
                pr.y = ny;
            }

            if pr.friendly {
                // Friendly shots also shatter Arcane Urns!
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
                            if pr.cluster > 0 || (pr.charged && solar_nova) {
                                Self::spawn_cluster(&mut spawns, pr.x, pr.y, pr.damage, pr.cluster, pr.charged && solar_nova);
                            }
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
        self.world.projectiles.extend(spawns);
        if deflected { self.audio.trigger(Sfx::Deflect); }
        for (dx, dy) in deflect_pops {
            self.world.dmg_pops.push(DamagePop {
                x: dx, y: dy, text: "DINK".into(), color: 0xB8C6DB, life: 22,
            });
        }
        for (ux, uy) in broken_urns {
            self.on_urn_broken(ux, uy);
        }
        for (ei, dmg, frost) in hits {
            self.damage_enemy(ei, dmg, frost);
        }
        if hurt { self.hurt_player(); }
    }

    fn spawn_cluster(out: &mut Vec<Projectile>, x: f32, y: f32, base_dmg: i32, level: u8, nova: bool) {
        let count = if nova { 8 } else { (2 + level as usize * 2).min(6) };
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU + 0.35;
            out.push(Projectile {
                x, y,
                vx: ang.cos() * if nova { 4.4 } else { 3.6 },
                vy: ang.sin() * if nova { 4.4 } else { 3.6 },
                damage: (base_dmg / 2).max(1),
                size: if nova { 5 } else { 3 },
                color: if nova { 0xFFD23F } else { 0xFF4F5E },
                friendly: true,
                bounces: 0,
                pierce: if nova { 2 } else { 0 },
                sawblade: false,
                frost: false,
                cluster: 0,
                homing: 0,
                charged: false,
                life: if nova { 22 } else { 15 },
                hit_ids: Vec::new(),
            });
        }
    }

    fn damage_enemy(&mut self, idx: usize, dmg: i32, frost: bool) {
        let mut killed = None;
        let mut pop_pos = None;
        let mut chain_src = None;
        let mut shown_dmg = dmg;
        if let Some(e) = self.world.enemies.get_mut(idx) {
            if !e.alive { return; }
            let is_boss = matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign);
            // Isaac-style boss armor: caps per-hit spikes AND gently throttles bullet-spam melts!
            let eff_dmg = if is_boss {
                let cap = 4 + self.world.floor as i32;
                let armor_div = 1.0 + (self.world.boss_dps_bucket / (10.0 + self.world.floor as f32 * 4.0)).min(2.6);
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
            pop_pos = Some((e.x, e.y - if is_boss { 36.0 } else { 22.0 }));
            chain_src = Some((e.x, e.y - 10.0));
            if e.hp <= 0 {
                e.alive = false;
                killed = Some((e.x, e.y - 10.0, is_boss, e.is_elite));
            }
        }
        if let Some((px, py)) = pop_pos {
            self.world.dmg_pops.push(DamagePop {
                x: px, y: py, text: format!("{shown_dmg}"),
                color: if frost { 0x7CF3FF } else if shown_dmg >= 3 { 0xFFD23F } else { 0xFFB042 },
                life: 24,
            });
        }
        // Chain Spark lightning arc to nearest other enemy!
        if self.world.stats.chain_level > 0 {
            if let Some((sx, sy)) = chain_src {
                let mut chains = (self.world.stats.chain_level as usize) + if self.has_synergy(Synergy::Thunderbolt) { 1 } else { 0 };
                let mut prev = idx;
                let mut lx = sx;
                let mut ly = sy;
                while chains > 0 {
                    chains -= 1;
                    let target = self.world.enemies.iter().enumerate()
                        .filter(|&(oi, oe)| oi != prev && oe.alive && oe.spawn_in == 0)
                        .map(|(oi, oe)| (oi, (oe.x - lx).powi(2) + ((oe.y - 10.0) - ly).powi(2)))
                        .filter(|&(_, d2)| d2 < 120.0 * 120.0)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    let Some((ti, _)) = target else { break; };
                    let (tx, ty) = (self.world.enemies[ti].x, self.world.enemies[ti].y - 10.0);
                    self.world.arcs.push(LightningArc { x0: lx, y0: ly, x1: tx, y1: ty, life: 10 });
                    self.world.enemies[ti].hp -= 1;
                    self.world.enemies[ti].hurt_flash = 4;
                    if self.world.enemies[ti].hp <= 0 {
                        self.world.enemies[ti].alive = false;
                        self.world.score += 100;
                        self.spawn_burst(tx, ty, 0x6EF7FF, 8);
                    }
                    lx = tx; ly = ty; prev = ti;
                }
            }
        }
        if let Some((ex, ey, is_boss, is_elite)) = killed {
            self.world.kill_count += 1;
            if self.world.stats.vamp_level > 0 && self.world.kill_count % 6 == 0 {
                self.world.hp = (self.world.hp + 1).min(self.world.stats.max_hp);
                self.world.dmg_pops.push(DamagePop { x: self.world.px, y: self.world.py - 28.0, text: "+1 HP".into(), color: 0xFF5A8A, life: 36 });
            }
            self.world.score += if is_boss { 500 } else if is_elite { 250 } else { 100 };
            self.world.shake = if is_boss { 10 } else if is_elite { 5 } else { 3 };
            self.world.hitstop = if is_boss { 6 } else { 2 };
            self.audio.trigger(Sfx::Kill);
            self.spawn_burst(ex, ey, if is_elite { 0xFFD23F } else { 0xFFB042 }, if is_boss { 28 } else { 12 });
            self.spawn_burst(ex, ey, 0xFFE26A, if is_boss { 16 } else { 5 });
            // Tightened Isaac economy: save coins carefully for Shop relics & potions!
            let lucky_bonus = if self.world.stats.lucky_level > 0 { 1 } else { 0 } + if self.has_synergy(Synergy::GoldenWrath) { 1 } else { 0 };
            let base_coins = if is_boss {
                5 + self.world.rng.range(3) // 5..=7G
            } else if is_elite {
                2 + self.world.rng.range(2) // 2..=3G
            } else if self.world.rng.range(100) < 55 {
                1
            } else {
                0
            };
            let coins = (base_coins + if base_coins > 0 { lucky_bonus } else { 0 }).min(12);
            for i in 0..coins {
                let spread = (i as f32 - (coins as f32 - 1.0) * 0.5) * 0.8;
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ex, y: ey,
                    vx: spread.clamp(-2.8, 2.8),
                    vy: -2.8 - (i as f32 % 3.0) * 0.6,
                    life: 700,
                });
            }
            if is_elite && self.world.rng.range(100) < 40 {
                self.world.soul_hp = (self.world.soul_hp + 1).min(6);
            }
        } else {
            self.audio.trigger(Sfx::Hit);
        }
    }

    fn update_pickups(&mut self) {
        let px = self.world.px;
        let py = self.world.py - 10.0;
        let mut healed = 0;
        let mut gained_gold = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in self.world.pickups.drain(..) {
            if pk.life == 0 { continue; }
            pk.life -= 1;
            // Gentle coin magnet when nearby
            let dx = px - pk.x;
            let dy = py - pk.y;
            let d = (dx * dx + dy * dy).sqrt();
            if pk.kind == PickupKind::Coin && d < 52.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.35;
                pk.vy += (dy / d) * 0.35;
            } else {
                pk.vy = (pk.vy + 0.25).min(5.0);
                pk.vx *= 0.94;
            }
            pk.x = (pk.x + pk.vx).clamp(24.0, SCREEN_W as f32 - 24.0);
            pk.y += pk.vy;
            if pk.y >= 15.0 * 16.0 { pk.y = 15.0 * 16.0; pk.vy = -pk.vy.abs() * 0.35; if pk.vy.abs() < 0.8 { pk.vy = 0.0; } }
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
        if gained_gold > 0 {
            self.world.gold += gained_gold;
            self.world.score += gained_gold * 25;
            self.audio.trigger(Sfx::Pickup);
        }
        if healed > 0 {
            self.world.hp = (self.world.hp + healed).min(self.world.stats.max_hp);
            self.audio.trigger(Sfx::Pickup);
        }
    }

    fn hurt_player(&mut self) {
        if self.world.hurt_timer > 0 || self.world.mode != Mode::Playing { return; }
        self.world.hurt_timer = 58;
        self.world.vy = -3.8;
        self.world.shake = 5;
        // Arcane Shield Hearts (blue souls) absorb hits FIRST without ruining your No-Hit Sun Altar deal!
        if self.world.soul_hp > 0 {
            self.world.soul_hp -= 1;
            self.audio.trigger(Sfx::Deflect);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0x5CEBFF, 10);
            return;
        }
        self.world.hp -= 1;
        self.world.floor_red_hit = true;
        if self.world.hp <= 0 {
            if self.world.revives > 0 {
                self.world.revives -= 1;
                self.world.hp = 4.min(self.world.stats.max_hp);
                self.world.hurt_timer = 90;
                self.world.banner = Some(("PHOENIX REVIVE!".into(), "RISEN FROM ASHES".into(), 0xFFF275, 130));
                self.audio.trigger(Sfx::BossWin);
                self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFFF275, 28);
                return;
            }
            self.world.hp = 0;
            self.world.mode = Mode::Dead;
            self.record_high_score();
            self.audio.trigger(Sfx::Death);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFFB042, 22);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.px, self.world.py - 12.0, 0xFF7B7B, 8);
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

    fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.shake > 0 { ((self.world.tick as i32 * 7) % 5) - 2 } else { 0 };
        let sy_off = if self.world.shake > 0 { ((self.world.tick as i32 * 13) % 5) - 2 } else { 0 };
        let room = &self.world.rooms[self.world.cur_room];

        // 5 distinct Floor Biome DNAs (Dusk Citadel, Sunken Crypt, Clockwork Vault, Cinder Sanctum, Solar Spire!)
        let b_info = floor_biome(self.world.floor);
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = match (room.kind, b_info.id) {
                (RoomKind::Boss, 4) => (38 + t / 12, 26 + t / 16, 48 + t / 12),
                (RoomKind::Boss, _) => (42 + t / 12, 16 + t / 24, 32 + t / 16),
                (RoomKind::Shop, _) => (36 + t / 16, 26 + t / 18, 44 + t / 14),
                (_, 0) => (18 + t / 18, 22 + t / 18, 42 + t / 10), // Dusk Citadel
                (_, 1) => (10 + t / 24, 32 + t / 12, 42 + t / 10), // Sunken Crypt
                (_, 2) => (32 + t / 14, 24 + t / 18, 16 + t / 22), // Clockwork Vault
                (_, 3) => (42 + t / 11, 18 + t / 22, 18 + t / 22), // Cinder Sanctum
                _ => (24 + t / 14, 20 + t / 18, 44 + t / 12),      // Solar Spire
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill((r << 16) | (g << 8) | b);
        }

        // Biome pillars & gently rising ambient motes (bubbles/sparks/embers/starlight!)
        for bx in (0..SCREEN_W as i32).step_by(48) {
            fill_rect_alpha(fb, bx + sx_off, 32, 6, SCREEN_H as i32 - 48, b_info.pillar_color, 90);
        }
        for m in 0..14u32 {
            let mx = ((m * 37 + self.world.floor * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 20 - (((self.world.tick + m * 23) % 230) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 4.0) as i32;
            fill_rect_alpha(fb, mx + drift, my, if m % 3 == 0 { 2 } else { 1 }, if m % 3 == 0 { 2 } else { 1 }, b_info.mote_color, 110);
        }

        // Cozy Shop rug & Merchant NPC
        if room.kind == RoomKind::Shop {
            fill_rect(fb, 92 + sx_off, 15 * TILE - 4 + sy_off, 296, 5, 0x9C2847);
            fill_rect(fb, 96 + sx_off, 15 * TILE - 3 + sy_off, 288, 2, 0xFFD23F);
            draw_merchant(fb, 240 + sx_off, 15 * TILE - 4 + sy_off, self.world.tick);
            draw_text_shadow(fb, 188 + sx_off, 52 + sy_off, "ARCANE BAZAAR", 0xFFD23F, 1);
        }

        // Biome-themed Tilemap
        for ty in 0..ROOM_H as i32 {
            for tx in 0..ROOM_W as i32 {
                let t = room.tiles[ty as usize * ROOM_W + tx as usize];
                let x = tx * TILE + sx_off;
                let y = ty * TILE + sy_off;
                match t {
                    RoomTile::Solid => {
                        fill_rect(fb, x, y, TILE, TILE, b_info.stone_dark);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, TILE - 2, b_info.stone_mid);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, b_info.stone_hi);
                        stroke_rect(fb, x, y, TILE, TILE, b_info.stone_edge);
                    }
                    RoomTile::Platform => {
                        let is_exit_grate = room.cleared && room.door_d && ty == 15 && (13..=16).contains(&tx);
                        if is_exit_grate {
                            fill_rect(fb, x, y, TILE, 6, 0x1E2F3A);
                            fill_rect(fb, x + 2, y + 1, TILE - 4, 3, 0x7CF3FF);
                        } else {
                            fill_rect(fb, x, y, TILE, 6, b_info.stone_edge);
                            fill_rect(fb, x + 1, y + 1, TILE - 2, 3, b_info.plat_top);
                            fill_rect(fb, x + 1, y + 4, TILE - 2, 1, b_info.plat_bot);
                        }
                    }
                    RoomTile::Spike => {
                        for i in 0..2i32 {
                            let bx = x + i * 8;
                            for r in 0..8i32 {
                                fill_rect(fb, bx + (7 - r) / 2, y + 8 + r, r + 1, 1, 0xFF5A5A);
                            }
                            put_px(fb, bx + 4, y + 8, 0xFFF2A6);
                        }
                    }
                    RoomTile::Air => {}
                }
            }
        }

        // Unmistakable Isaac-style ornate Doors (Boss Skull / Treasure Crown / Shop Coin!)
        if room.door_l { draw_special_door(fb, 0, self.door_dest_kind(-1, 0), room.cleared, self.world.tick); }
        if room.door_r { draw_special_door(fb, 1, self.door_dest_kind(1, 0), room.cleared, self.world.tick); }
        if room.door_u { draw_special_door(fb, 2, self.door_dest_kind(0, -1), room.cleared, self.world.tick); }
        if room.door_d { draw_special_door(fb, 3, self.door_dest_kind(0, 1), room.cleared, self.world.tick); }

        // Subtle diegetic Floor-1 Start room hints so players discover urns & controls naturally!
        if self.world.floor == 1 && room.kind == RoomKind::Start && self.world.mode == Mode::Playing {
            draw_text_shadow(fb, 38 + sx_off, 214 + sy_off, "CAST/DASH", 0x9DEFFF, 1);
            draw_text_shadow(fb, 388 + sx_off, 214 + sy_off, "CAST/DASH", 0x9DEFFF, 1);
            draw_text_shadow(fb, 102 + sx_off, 164 + sy_off, "JUMP", 0xFFE26A, 1);
            if room.door_d {
                draw_text_shadow(fb, 204 + sx_off, 212 + sy_off, "DOWN: EXIT", 0x7CF3FF, 1);
            }
        }

        // Breakable Arcane Urns
        for u in &room.urns {
            if !u.broken {
                draw_urn(fb, u.x as i32 + sx_off, u.y as i32 + sy_off);
            }
        }

        // EmberDash burning fire coals
        for c in &self.world.coals {
            let cx = c.x as i32 + sx_off;
            let cy = c.y as i32 + sy_off;
            let h = if (self.world.tick / 3) % 2 == 0 { 8 } else { 6 };
            fill_rect(fb, cx - 5, cy - h + 4, 10, h, 0xFF5A2B);
            fill_rect(fb, cx - 3, cy - h + 6, 6, (h - 2).max(2), 0xFFF275);
        }

        // Boss exit portal
        if room.floor_portal {
            let cx = 240 + sx_off;
            let by = 15 * TILE + sy_off;
            fill_rect(fb, cx - 14, by - 40, 28, 40, 0x170E1A);
            for dy in 0..36 {
                let ph = ((self.world.tick as i32) + dy * 2) % 14;
                let c = if ph < 4 { 0xFFF2A6 } else if ph < 9 { 0xFFA233 } else { 0xC94F1C };
                fill_rect(fb, cx - 11, by - 38 + dy, 22, 1, c);
            }
            stroke_rect(fb, cx - 12, by - 38, 24, 38, 0xFFE26A);
            if (self.world.px - 240.0).abs() < 44.0 && (self.world.py - 240.0).abs() < 44.0 {
                let ptxt = "UP: NEXT FLOOR";
                draw_text_shadow(fb, cx - (ptxt.len() as i32 * 3), by - 54, ptxt, 0xFFF2A6, 1);
            }
        }

        // Pedestals
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + sx_off, p.y as i32 + sy_off, p.kind, p.price, self.world.gold, self.world.tick);
                if (self.world.px - p.x).abs() < 46.0 {
                    let (label, desc, lcol) = match p.kind {
                        PedestalKind::Relic(it) | PedestalKind::AltarDeal(it) => (it.name(), it.desc(), it.color()),
                        PedestalKind::HeartPotion => ("HEART POTION", "+4 VITAL HP", 0xFF5A8A),
                        PedestalKind::SoulOrb => ("SOUL SHIELD", "+2 BLUE SHIELDS", 0x5CEBFF),
                    };
                    draw_text_shadow(fb, p.x as i32 - (desc.len() as i32 * 3) + sx_off, p.y as i32 - 54 + sy_off, desc, 0xB8C6DB, 1);
                    draw_text_shadow(fb, p.x as i32 - (label.len() as i32 * 3) + sx_off, p.y as i32 - 64 + sy_off, label, lcol, 1);
                    if matches!(p.kind, PedestalKind::AltarDeal(_)) {
                        let hint = if self.world.hp > 2 { "UP: TRADE 2 HP" } else { "NEED 3+ HP" };
                        draw_text_shadow(fb, p.x as i32 - (hint.len() as i32 * 3) + sx_off, p.y as i32 - 74 + sy_off, hint, 0xFF6B6B, 1);
                    } else if p.price > 0 {
                        let hint = if self.world.gold >= p.price { "UP: BUY" } else { "NEED GOLD" };
                        draw_text_shadow(fb, p.x as i32 - (hint.len() as i32 * 3) + sx_off, p.y as i32 - 74 + sy_off, hint, 0xECFCFF, 1);
                    } else {
                        let hint = "UP: TAKE";
                        draw_text_shadow(fb, p.x as i32 - (hint.len() as i32 * 3) + sx_off, p.y as i32 - 74 + sy_off, hint, 0xFFF2A6, 1);
                    }
                }
            }
        }

        // Dash afterimages
        for &(ax, ay, _fr, life) in &self.world.afterimages {
            fill_rect_alpha(fb, ax as i32 - 7 + sx_off, ay as i32 - 22 + sy_off, 14, 22, 0xFFB042, life as u32 * 18);
        }

        // Pickups (gleaming coins & hearts)
        for pk in &self.world.pickups {
            let x = pk.x as i32 + sx_off;
            let y = pk.y as i32 - 5 + sy_off;
            match pk.kind {
                PickupKind::Coin => draw_coin_icon(fb, x, y, self.world.tick),
                PickupKind::Heart => {
                    fill_rect(fb, x - 4, y - 4, 8, 8, 0x170E1A);
                    fill_rect(fb, x - 3, y - 3, 6, 6, 0xFF5A8A);
                    put_px(fb, x - 2, y - 2, 0xFFFFFF);
                }
            }
        }

        // Enemies (spawn ring + Elite rim + Gargoyle aim-line + Slime hop chevron + mini HP bars!)
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + sx_off;
            let ey = e.y as i32 + sy_off;
            if e.spawn_in > 0 {
                let r = (e.spawn_in as i32 / 3) + 4;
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
                        // Crisp dotted aim line showing EXACT incoming shot trajectory!
                        let dx = self.world.px - e.x;
                        let dy = (self.world.py - 11.0) - (e.y - 12.0);
                        for step in 1..10 {
                            let t = step as f32 / 10.0;
                            let lx = (e.x + dx * t) as i32 + sx_off;
                            let ly = (e.y - 12.0 + dy * t) as i32 + sy_off;
                            fill_rect(fb, lx, ly, 2, 2, if (self.world.tick / 2) % 2 == 0 { 0xFFE26A } else { 0xFF4757 });
                        }
                    }
                    draw_gargoyle(fb, ex, ey, self.world.px >= e.x, ch, e.telegraph);
                }
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, ch, self.world.tick),
                EnemyKind::HopSlime => {
                    if e.telegraph {
                        let arrow = if self.world.px < e.x { "<" } else { ">" };
                        draw_text_shadow(fb, ex - 3, ey - 22, arrow, 0xFFF2A6, 1);
                    }
                    draw_slime(fb, ex, ey, e.vy, ch, e.telegraph);
                }
                EnemyKind::IronSentinel => {
                    draw_iron_sentinel(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    let max_h = 84;
                    let fill_h = ((e.hp.max(0) * max_h) / e.max_hp.max(1)).min(max_h);
                    fill_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0x101321);
                    stroke_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0xFFE26A);
                    fill_rect(fb, SCREEN_W as i32 - 20, 70 + (max_h - fill_h), 6, fill_h, if e.hp <= e.max_hp / 2 { 0xFF2E4C } else { 0xFF5A5A });
                }
                EnemyKind::PyroArchon => {
                    draw_pyro_archon(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    let max_h = 84;
                    let fill_h = ((e.hp.max(0) * max_h) / e.max_hp.max(1)).min(max_h);
                    fill_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0x101321);
                    stroke_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0xFF4757);
                    fill_rect(fb, SCREEN_W as i32 - 20, 70 + (max_h - fill_h), 6, fill_h, if e.hp <= e.max_hp / 2 { 0xFFD23F } else { 0xFF7B29 });
                }
                EnemyKind::SolarSovereign => {
                    draw_solar_sovereign(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    let max_h = 92;
                    let fill_h = ((e.hp.max(0) * max_h) / e.max_hp.max(1)).min(max_h);
                    fill_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, 0x101321);
                    stroke_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, 0xFFF2A6);
                    fill_rect(fb, SCREEN_W as i32 - 20, 66 + (max_h - fill_h), 6, fill_h, if e.hp <= e.max_hp / 2 { 0xFF4757 } else { 0xFFD23F });
                }
            }
            // Mini HP bar above wounded regular enemies!
            if !matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                fill_rect(fb, ex - 8, ey - 24, bw, 3, 0x101321);
                fill_rect(fb, ex - 8, ey - 24, fw, 3, if e.is_elite { 0xFFD23F } else { 0xFF5A5A });
            }
        }

        // Chain Spark lightning arcs!
        for a in &self.world.arcs {
            for s in 0..10 {
                let t = s as f32 / 10.0;
                let jitter = if s % 2 == 0 { 2.0 } else { -2.0 };
                let lx = (a.x0 + (a.x1 - a.x0) * t) as i32 + sx_off;
                let ly = (a.y0 + (a.y1 - a.y0) * t + jitter) as i32 + sy_off;
                fill_rect(fb, lx, ly, 2, 2, if s % 2 == 0 { 0xFFFFFF } else { 0x6EF7FF });
            }
        }

        // Floating Damage Numbers
        for d in &self.world.dmg_pops {
            draw_text_shadow(fb, d.x as i32 - (d.text.len() as i32 * 3) + sx_off, d.y as i32 + sy_off, &d.text, d.color, 1);
        }

        // High-contrast Projectiles (enemy orbs = bright magenta-red with white core!)
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + sx_off;
            let y = pr.y as i32 + sy_off;
            let sz = pr.size;
            if !pr.friendly {
                fill_rect(fb, x - sz / 2 - 1, y - sz / 2 - 1, sz + 2, sz + 2, 0x170E1A);
                fill_rect(fb, x - sz / 2, y - sz / 2, sz, sz, 0xFF2E6E);
                let core = if (self.world.tick / 3) % 2 == 0 { 0xFFFFFF } else { 0xFFE26A };
                fill_rect(fb, x - 1, y - 1, 2, 2, core);
            } else if pr.sawblade {
                fill_rect(fb, x - sz / 2 - 1, y - sz / 2 - 1, sz + 2, sz + 2, 0x170E1A);
                fill_rect(fb, x - sz / 2, y - sz / 2, sz, sz, pr.color);
                if (self.world.tick & 2) == 0 {
                    put_px(fb, x - sz / 2 - 1, y, 0xFFFFFF);
                    put_px(fb, x + sz / 2 + 1, y, 0xFFFFFF);
                } else {
                    put_px(fb, x, y - sz / 2 - 1, 0xFFFFFF);
                    put_px(fb, x, y + sz / 2 + 1, 0xFFFFFF);
                }
            } else {
                fill_rect(fb, x - sz / 2 - 1, y - sz / 2 - 1, sz + 2, sz + 2, 0x170E1A);
                fill_rect(fb, x - sz / 2, y - sz / 2, sz, sz, pr.color);
                put_px(fb, x - 1, y - 1, 0xFFFFFF);
            }
        }

        // Themed Wizard (Amber / Frost / Storm!)
        if self.world.mode != Mode::Dead {
            let charge_lv = if self.world.charge_ticks >= 48 { 2 } else if self.world.charge_ticks >= 18 { 1 } else { 0 };
            draw_mage_themed(
                fb,
                self.world.px as i32 + sx_off,
                self.world.py as i32 + sy_off,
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
                let ox = (self.world.px + ang.cos() * 26.0) as i32 + sx_off;
                let oy = (self.world.py - 12.0 + ang.sin() * 26.0) as i32 + sy_off;
                fill_rect(fb, ox - 4, oy - 4, 8, 8, 0x170E1A);
                fill_rect(fb, ox - 3, oy - 3, 6, 6, 0x57E37A);
                put_px(fb, ox - 1, oy - 1, 0xE8FFE8);
            }
        }

        // Particles
        for pt in &self.world.particles {
            fill_rect(fb, pt.x as i32 + sx_off, pt.y as i32 + sy_off, pt.size, pt.size, pt.color);
        }
    }

    pub fn render(&mut self) {
        // Render current room cleanly
        let mut cur_buf = std::mem::take(&mut self.cur_room_fb);
        if cur_buf.len() != SCREEN_W * SCREEN_H { cur_buf.resize(SCREEN_W * SCREEN_H, 0); }
        self.render_room_to(&mut cur_buf);

        // Composite smooth directional slide transition!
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

        let fb = &mut self.fb;

        // Top HUD (Vital HP + Arcane Shield Hearts + Gold + Floor/Score + Active Spell pips + Mini-map!)
        if self.world.mode != Mode::Title {
            fill_rect_alpha(fb, 6, 4, 376, 22, 0x0B0814, 190);
            stroke_rect(fb, 6, 4, 376, 22, self.world.mage_class.accent());
            let mut pip_x = 12;
            for i in 0..self.world.stats.max_hp.min(12) {
                let col = if i < self.world.hp { 0xFFB042 } else { 0x261B33 };
                fill_rect(fb, pip_x, 9, 5, 11, col);
                if i < self.world.hp { put_px(fb, pip_x + 1, 10, 0xFFF2A6); }
                pip_x += 7;
            }
            for _ in 0..self.world.soul_hp.min(6) {
                fill_rect(fb, pip_x, 9, 5, 11, 0x38D1FF);
                put_px(fb, pip_x + 1, 10, 0xFFFFFF);
                pip_x += 7;
            }
            let info_x = pip_x.max(114) + 6;
            draw_coin_icon(fb, info_x, 14, self.world.tick);
            draw_text_shadow(fb, info_x + 8, 11, &format!("{}", self.world.gold), 0xFFD23F, 1);
            draw_text_shadow(fb, info_x + 34, 11, &format!("F{} {}", self.world.floor, self.world.score), 0xECFCFF, 1);

            // Active Spell 3-pip meter (Solar Nova — press E / Q / L1!)
            let sp_x = info_x + 104;
            let sp_ready = self.world.spell_charges > 0 && (self.world.tick / 12) % 2 == 0;
            draw_text_shadow(fb, sp_x, 11, "SP", if sp_ready { 0xFFF2A6 } else { 0xB8C6DB }, 1);
            for k in 0..3u8 {
                let px = sp_x + 16 + k as i32 * 8;
                let filled = k < self.world.spell_charges;
                let c = if filled { if sp_ready { 0xFFF7B8 } else { 0xFFD23F } } else { 0x2A203A };
                fill_rect(fb, px, 10, 6, 9, c);
                if !filled && k == self.world.spell_charges && self.world.spell_progress > 0 {
                    let ph = (self.world.spell_progress as i32 * 2).min(6);
                    fill_rect(fb, px + 1, 18 - ph, 4, ph, 0x9E7A2A);
                }
                stroke_rect(fb, px, 10, 6, 9, if filled { 0xFFE26A } else { 0x4A4169 });
            }

            if !self.world.synergies.is_empty() {
                draw_text_shadow(fb, sp_x + 44, 11, &format!("SYN:{}", self.world.synergies.len()), 0x9EFFE2, 1);
            }

            // Mini-map top-right (White=You, Red=Boss, Gold=Treasure, Mint=Shop, Cyan=Visited)
            let mm_x = SCREEN_W as i32 - 60;
            let mm_y = 6;
            fill_rect_alpha(fb, mm_x - 4, mm_y - 2, 58, 42, 0x0B0814, 190);
            stroke_rect(fb, mm_x - 4, mm_y - 2, 58, 42, 0x6A618F);
            for (ri, r) in self.world.rooms.iter().enumerate() {
                let rx = mm_x + (r.gx + 3) * 7;
                let ry = mm_y + (r.gy + 2) * 7;
                let col = if ri == self.world.cur_room {
                    0xFFFFFF
                } else if r.kind == RoomKind::Boss {
                    0xFF5A5A
                } else if r.kind == RoomKind::Shop {
                    0x57E37A
                } else if r.kind == RoomKind::Treasure {
                    0xFFE26A
                } else if r.visited {
                    0x7CF3FF
                } else {
                    0x3E3554
                };
                fill_rect(fb, rx, ry, 5, 5, col);
            }

            for (idx, &it) in self.world.items.iter().take(18).enumerate() {
                draw_item_icon(fb, 8 + idx as i32 * 12, 32, it);
            }

            if let Some((ref t1, ref t2, col, _)) = self.world.banner {
                fill_rect_alpha(fb, 120, 50, 240, 32, 0x0B0814, 210);
                stroke_rect(fb, 120, 50, 240, 32, col);
                draw_text_shadow(fb, 240 - (t1.len() as i32 * 3), 56, t1, col, 1);
                draw_text_shadow(fb, 240 - (t2.len() as i32 * 3), 68, t2, 0xECFCFF, 1);
            }
        }

        // Dramatic Isaac-style Boss VS Splash Card!
        if self.world.boss_intro > 0 {
            let slot = (self.world.floor.saturating_sub(1)) % 5;
            let boss_name = match slot {
                0 => "IRON SENTINEL",
                1 => "PYRO ARCHON",
                2 => "CLOCKWORK SENTINEL",
                3 => "CINDER ARCHON",
                _ => "SOLAR SOVEREIGN",
            };
            fill_rect_alpha(fb, 0, 74, SCREEN_W as i32, 116, 0x09040C, 220);
            fill_rect(fb, 0, 74, SCREEN_W as i32, 3, if slot == 4 { 0xFFD23F } else { 0xFF4757 });
            fill_rect(fb, 0, 187, SCREEN_W as i32, 3, if slot == 4 { 0xFFD23F } else { 0xFF4757 });
            draw_mage_themed(fb, 110, 164, true, true, false, false, true, false, 2, self.world.mage_class.palette(), self.world.tick);
            draw_text_shadow(fb, 226, 120, "VS", 0xFFD23F, 3);
            match slot {
                4 => draw_solar_sovereign(fb, 368, 134, false, false, true, self.world.tick),
                1 | 3 => draw_pyro_archon(fb, 368, 134, false, false, true, self.world.tick),
                _ => draw_iron_sentinel(fb, 368, 168, false, false, true, self.world.tick),
            }
            draw_text_shadow(fb, 66, 86, self.world.mage_class.name(), self.world.mage_class.accent(), 1);
            draw_text_shadow(fb, 304, 86, boss_name, if slot == 4 { 0xFFF2A6 } else { 0xFF6B6B }, 1);
        }

        if self.show_debug {
            stroke_rect(fb, self.world.px as i32 - 6, self.world.py as i32 - 22, 12, 22, 0x00FF88);
            for e in &self.world.enemies {
                if !e.alive { continue; }
                let (ehw, eh) = match e.kind {
                    EnemyKind::IronSentinel => (18, 40),
                    EnemyKind::SolarSovereign => (20, 38),
                    _ => (10, 18),
                };
                stroke_rect(fb, e.x as i32 - ehw, e.y as i32 - eh, ehw * 2, eh, 0xFF4466);
            }
            let s = &self.world.stats;
            draw_text(
                fb,
                8,
                SCREEN_H as i32 - 12,
                &format!("DMG:{} CD:{} BNC:{} PRC:{} SYN:{} REW:{}", s.damage, s.fire_cooldown, s.bounces, s.pierce, self.world.synergies.len(), self.rewind.len()),
                0x88FFCC,
                1,
            );
        }

        match self.world.mode {
            Mode::Title => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x090612, 146);
                let sel = self.selected_class;
                let unlocked = sel.is_unlocked(&self.meta);
                draw_mage_themed(fb, SCREEN_W as i32 / 2, 134, true, true, false, false, true, false, if unlocked { 2 } else { 0 }, sel.palette(), self.world.tick);
                draw_text_shadow(fb, 114, 24, "AMBER MAGE", 0xFFB042, 4);
                draw_text_shadow(fb, 116, 60, "5-FLOOR CAMPAIGN  ·  ARCANE RELICS", 0xFFE26A, 1);

                // Mage class selector arrows & unlock status
                draw_text_shadow(fb, 178, 120, "<", 0x7CF3FF, 2);
                draw_text_shadow(fb, 290, 120, ">", 0x7CF3FF, 2);
                let cname = sel.name();
                draw_text_shadow(fb, 240 - (cname.len() as i32 * 3), 144, cname, if unlocked { sel.accent() } else { 0x7E7894 }, 1);
                let sub = if unlocked { sel.perk_text() } else { sel.unlock_hint() };
                draw_text_shadow(fb, 240 - (sub.len() as i32 * 3), 156, sub, if unlocked { 0x9EFFE2 } else { 0xFF7B7B }, 1);

                if (self.world.tick / 24) % 2 == 0 {
                    let cta = if unlocked { "PRESS START / ENTER / Z" } else { "LOCKED — LEFT/RIGHT TO SELECT" };
                    draw_text_shadow(fb, 240 - (cta.len() as i32 * 3), 174, cta, if unlocked { 0x7CF3FF } else { 0xFF9F43 }, 1);
                }

                // Persistent Codex progress strip
                let meta_txt = format!(
                    "WINS:{}  BEST:F{}  HI:{}  CODEX:{}/28  SYN:{}/8",
                    self.meta.wins,
                    self.meta.best_floor,
                    self.meta.high_score,
                    self.meta.items_count(),
                    self.meta.synergies_count()
                );
                draw_text_shadow(fb, 240 - (meta_txt.len() as i32 * 3), 192, &meta_txt, 0xFFD23F, 1);

                draw_text_shadow(fb, 66, 212, "ARROWS/DPAD: MOVE  Z/SPACE: JUMP  X/J: CAST  UP: USE", 0xECFCFF, 1);
                draw_text_shadow(fb, 66, 226, "SHIFT/R1: DASH  E/Q/L1: NOVA  L2/BKSP: REWIND  F8", 0xFFB042, 1);
                draw_text_shadow(fb, 108, 240, "DOWN ON 'v' GRATE: EXIT DOWN   M: MUSIC   R: NEW", 0x9C94B8, 1);
            }
            Mode::Dead => {
                fill_rect_alpha(fb, 94, 82, 292, 98, 0x0B0814, 224);
                stroke_rect(fb, 94, 82, 292, 98, 0xFF5A5A);
                draw_text_shadow(fb, 148, 94, "FALL OF MAGE", 0xFF7B7B, 2);
                draw_text_shadow(fb, 118, 118, &format!("FLOOR {}  |  SCORE {}  |  RELICS {}", self.world.floor, self.world.score, self.world.items.len()), 0xFFE26A, 1);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 126, 132, &format!("BEST F{}  |  TIME {}:{:02}  |  SEED {:06X}", self.meta.best_floor, secs / 60, secs % 60, (self.world.seed & 0xFFFFFF) as u32), 0x9C94B8, 1);
                draw_text_shadow(fb, 130, 152, "ENTER/A: NEW RUN  |  L2: REWIND", 0xECFCFF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 84, 70, 312, 118, 0x0B0814, 232);
                stroke_rect(fb, 84, 70, 312, 118, 0xFFD23F);
                draw_text_shadow(fb, 168, 84, "VICTORY!", 0xFFD23F, 3);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 114, 116, &format!("{}  ·  TIME {}:{:02}", self.world.mage_class.name(), secs / 60, secs % 60), self.world.mage_class.accent(), 1);
                draw_text_shadow(fb, 112, 130, &format!("SCORE {}  |  RELICS {}  |  SYN {}", self.world.score, self.world.items.len(), self.world.synergies.len()), 0xFFF2A6, 1);
                draw_text_shadow(fb, 132, 144, &format!("WINS: {}  |  CODEX {}/28  |  SEED {:06X}", self.meta.wins, self.meta.items_count(), (self.world.seed & 0xFFFFFF) as u32), 0x9EFFE2, 1);
                draw_text_shadow(fb, 108, 164, "ENTER/A: NEW RUN   |   UP: ENDLESS +", 0x7CF3FF, 1);
            }
            Mode::Playing => {}
        }
    }
}
