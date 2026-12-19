//! Amber Mage: crisp Mega Man-DNA action platformer fused with Binding of Isaac
//! stacking relic synergies, seeded dungeon floors, boss duels, live rewind,
//! and F8 hitbox/stats overlay.

use std::collections::VecDeque;

use crate::audio::{ChiptuneEngine, Sfx};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::items::{draw_item_icon, ItemId, Stats};
use crate::rooms::{generate_floor, EnemyKind, Rng, RoomData, RoomKind, RoomTile, ROOM_H, ROOM_W, TILE};
use crate::sprites::{
    draw_amber_mage, draw_gargoyle, draw_hardhat, draw_iron_sentinel, draw_pedestal, draw_slime,
    draw_wisp,
};
use crate::traits::{btn, InputState};

const GRAVITY: f32 = 0.36;
const MAX_FALL: f32 = 6.8;
const RUN_SPEED: f32 = 2.45;
const JUMP_VEL: f32 = -6.9;
const REWIND_CAP: usize = 600;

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
    pub shielded: bool,
    pub chill: u8,
    pub hurt_flash: u8,
    pub phase: u8,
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
    pub storm: u8,
    pub charged: bool,
    pub life: u16,
    pub hit_ids: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub heal: bool,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    Playing,
    Dead,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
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
    pub score: u32,
    pub items: Vec<ItemId>,
    pub stats: Stats,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub afterimages: Vec<(f32, f32, bool, u8)>,
    pub banner: Option<(String, String, u32, u16)>, // (title, desc, color, frames)
    pub chrono_slow: u8,
    pub hitstop: u8,
    pub shake: u8,
    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_dash: bool,
    pub prev_start: bool,
    pub room_grace: u8,
}

pub struct AmberGame {
    pub world: WorldState,
    pub audio: ChiptuneEngine,
    rewind: VecDeque<WorldState>,
    pub show_debug: bool,
    pub fb: Vec<u32>,
}

impl AmberGame {
    pub fn new(sample_rate: u32, seed: u64) -> Self {
        let mut g = Self {
            world: Self::init_world(Mode::Title, seed),
            audio: ChiptuneEngine::new(sample_rate),
            rewind: VecDeque::with_capacity(REWIND_CAP),
            show_debug: false,
            fb: vec![0; SCREEN_W * SCREEN_H],
        };
        g.enter_room(0, 240.0, 15.0 * 16.0);
        g
    }

    pub fn restart(&mut self, seed: u64, start_playing: bool) {
        self.world = Self::init_world(if start_playing { Mode::Playing } else { Mode::Title }, seed);
        self.rewind.clear();
        self.audio.reset_music();
        self.enter_room(0, 240.0, 15.0 * 16.0);
    }

    pub fn rewind_frame(&mut self) -> bool {
        if let Some(prev) = self.rewind.pop_back() {
            self.world = prev;
            true
        } else {
            false
        }
    }

    fn init_world(mode: Mode, seed: u64) -> WorldState {
        let mut rng = Rng::new(seed);
        let rooms = generate_floor(1, seed, &mut rng);
        let stats = Stats::from_items(&[]);
        WorldState {
            mode,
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
            score: 0,
            items: Vec::new(),
            stats,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            afterimages: Vec::new(),
            banner: None,
            chrono_slow: 0,
            hitstop: 0,
            shake: 0,
            prev_a: false,
            prev_b: false,
            prev_dash: false,
            prev_start: false,
            room_grace: 0,
        }
    }

    fn enter_room(&mut self, room_idx: usize, spawn_x: f32, spawn_y: f32) {
        self.world.cur_room = room_idx;
        self.world.px = spawn_x;
        self.world.py = spawn_y;
        self.world.projectiles.clear();
        self.world.pickups.clear();
        self.world.afterimages.clear();
        self.world.enemies.clear();
        self.world.room_grace = 16;

        let room = &mut self.world.rooms[room_idx];
        room.visited = true;
        if !room.cleared {
            for sp in &room.spawns {
                let (hp, phase) = match sp.kind {
                    EnemyKind::HardHat => (3 + (self.world.floor as i32 - 1), 0),
                    EnemyKind::Gargoyle => (4 + (self.world.floor as i32 - 1), 0),
                    EnemyKind::FlutterWisp => (2 + (self.world.floor as i32 - 1), 0),
                    EnemyKind::HopSlime => (3 + (self.world.floor as i32 - 1), 0),
                    EnemyKind::IronSentinel => (26 + (self.world.floor as i32 - 1) * 12, 0),
                };
                self.world.enemies.push(Enemy {
                    kind: sp.kind,
                    x: sp.x,
                    y: sp.y,
                    vx: 0.0,
                    vy: 0.0,
                    hp,
                    max_hp: hp,
                    alive: true,
                    timer: 20,
                    shielded: false,
                    chill: 0,
                    hurt_flash: 0,
                    phase,
                });
            }
        }
    }

    fn next_floor(&mut self) {
        self.world.floor += 1;
        let next_seed = self.world.seed.wrapping_add(self.world.floor as u64 * 0x9E37);
        let mut rng = Rng::new(next_seed);
        self.world.rooms = generate_floor(self.world.floor, next_seed, &mut rng);
        self.world.rng = rng;
        self.world.hp = (self.world.hp + 2).min(self.world.stats.max_hp);
        self.world.banner = Some((
            format!("FLOOR {}", self.world.floor),
            "DEEPER INTO THE CITADEL".into(),
            0xFFD23F,
            120,
        ));
        self.audio.trigger(Sfx::BossWin);
        self.enter_room(0, 240.0, 15.0 * 16.0);
    }

    pub fn grant_item(&mut self, item: ItemId) {
        self.world.items.push(item);
        let prev_max = self.world.stats.max_hp;
        self.world.stats = Stats::from_items(&self.world.items);
        if item == ItemId::VitalChalice {
            self.world.hp = self.world.stats.max_hp;
        } else if self.world.stats.max_hp > prev_max {
            self.world.hp = (self.world.hp + (self.world.stats.max_hp - prev_max))
                .min(self.world.stats.max_hp);
        }
        self.world.score += 150;
        self.world.banner = Some((item.name().into(), item.desc().into(), item.color(), 145));
        self.audio.trigger(Sfx::ItemGet);
        self.spawn_burst(self.world.px, self.world.py - 12.0, item.color(), 16);
    }

    pub fn step_frame(&mut self, input: InputState, dash_pressed: bool) -> Vec<i16> {
        let p1 = input.p1;
        let a_now = (p1 & btn::A) != 0;
        let b_now = (p1 & btn::B) != 0;
        let start_now = (p1 & btn::START) != 0;
        let a_edge = a_now && !self.world.prev_a;
        let b_edge = b_now && !self.world.prev_b;
        let b_release = !b_now && self.world.prev_b;
        let dash_edge = dash_pressed && !self.world.prev_dash;
        let start_edge = start_now && !self.world.prev_start;
        self.world.prev_a = a_now;
        self.world.prev_b = b_now;
        self.world.prev_dash = dash_pressed;
        self.world.prev_start = start_now;

        let in_boss = self.world.rooms[self.world.cur_room].kind == RoomKind::Boss
            && !self.world.rooms[self.world.cur_room].cleared;

        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if a_edge || b_edge || start_edge {
                    self.world.mode = Mode::Playing;
                    self.world.banner = Some((
                        "FLOOR 1".into(),
                        "CLAIM THE STARTER RELIC!".into(),
                        0xFFA233,
                        120,
                    ));
                    self.audio.trigger(Sfx::Pickup);
                }
                return self.audio.step_frame_stereo(false, false);
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if start_edge || a_edge {
                    let next_seed = self.world.seed.wrapping_add(self.world.tick as u64 + 13);
                    self.restart(next_seed, true);
                }
                return self.audio.step_frame_stereo(false, false);
            }
            Mode::Playing => {}
        }

        // Snapshot into rewind buffer
        if self.rewind.len() >= REWIND_CAP {
            self.rewind.pop_front();
        }
        self.rewind.push_back(self.world.clone());

        self.world.tick = self.world.tick.wrapping_add(1);
        if self.world.room_grace > 0 { self.world.room_grace -= 1; }
        if self.world.chrono_slow > 0 { self.world.chrono_slow -= 1; }
        if self.world.shake > 0 { self.world.shake -= 1; }
        if let Some((_, _, _, ref mut f)) = self.world.banner {
            if *f > 1 { *f -= 1; } else { self.world.banner = None; }
        }
        if self.world.hitstop > 0 {
            self.world.hitstop -= 1;
            self.update_particles();
            return self.audio.step_frame_stereo(true, in_boss);
        }

        // Timers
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
        let up = (p1 & btn::UP) != 0;
        let down = (p1 & btn::DOWN) != 0;

        // Snappy Arcade Dash (fixed crisp burst + brief i-frames + afterimages!)
        if dash_edge && self.world.dash_timer == 0 && self.world.dash_cd == 0 {
            if right { self.world.facing_right = true; }
            if left { self.world.facing_right = false; }
            self.world.dash_timer = 11;
            self.world.dash_cd = 26;
            self.world.vy = 0.0;
            self.audio.trigger(Sfx::Dash);
        }

        // Crisp Mega Man-style horizontal movement (stop on a dime!)
        if self.world.dash_timer > 0 {
            self.world.dash_timer -= 1;
            self.world.vx = if self.world.facing_right { 5.4 } else { -5.4 };
            self.world.vy = 0.0;
            if self.world.tick % 2 == 0 {
                self.world.afterimages.push((self.world.px, self.world.py, self.world.facing_right, 8));
            }
        } else if right && !left {
            self.world.facing_right = true;
            self.world.vx = RUN_SPEED;
        } else if left && !right {
            self.world.facing_right = false;
            self.world.vx = -RUN_SPEED;
        } else {
            self.world.vx = 0.0;
        }

        // Crisp Jump (coyote + buffer + variable height + Wind Boots air jumps!)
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

        // Gravity
        if self.world.dash_timer == 0 {
            self.world.vy = (self.world.vy + GRAVITY).min(MAX_FALL);
        }

        // Shoot / Sunfire Core charge!
        if self.world.stats.can_charge {
            if b_now {
                self.world.charge_ticks = self.world.charge_ticks.saturating_add(1);
                if b_edge && self.world.fire_cd == 0 {
                    self.fire_volley(left, right, up, down, false);
                }
            } else if b_release {
                if self.world.charge_ticks >= 32 {
                    self.fire_volley(left, right, up, down, true);
                }
                self.world.charge_ticks = 0;
            }
        } else {
            self.world.charge_ticks = 0;
            if b_now && self.world.fire_cd == 0 {
                self.fire_volley(left, right, up, down, false);
            }
        }

        // Move & collide cleanly against room tilemap
        let hw = 6.0;
        let h = 20.0;
        self.world.px += self.world.vx;
        self.resolve_x(hw, h);
        let prev_y = self.world.py;
        self.world.py += self.world.vy;
        self.world.on_ground = false;
        self.resolve_y(hw, h, prev_y, down);

        // Check doors (only when room is cleared!)
        if self.world.rooms[self.world.cur_room].cleared && self.world.room_grace == 0 {
            self.check_doors();
        }

        // Check Treasure Pedestals (walk right over to claim!)
        let mut claimed = None;
        for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter().enumerate() {
            if !p.taken && (self.world.px - p.x).abs() < 16.0 && (self.world.py - p.y).abs() < 26.0 {
                claimed = Some((i, p.item));
                break;
            }
        }
        if let Some((idx, item)) = claimed {
            // In Treasure rooms (2 pedestals), picking 1 consumes the other — classic BOI choice!
            let is_treasure = self.world.rooms[self.world.cur_room].kind == RoomKind::Treasure;
            for (i, p) in self.world.rooms[self.world.cur_room].pedestals.iter_mut().enumerate() {
                if i == idx || is_treasure {
                    p.taken = true;
                }
            }
            self.grant_item(item);
        }

        // Floor Portal after beating Iron Sentinel!
        if self.world.rooms[self.world.cur_room].floor_portal
            && (self.world.px - 240.0).abs() < 18.0
            && (self.world.py - 240.0).abs() < 32.0
        {
            self.next_floor();
            return self.audio.step_frame_stereo(true, false);
        }

        // Update Bramble Ring orbiting shield orbs (block enemy bullets + shred foes!)
        self.update_shield_orbs();

        // Update enemies & projectiles
        self.update_enemies(hw, h);
        self.update_projectiles();
        self.update_pickups();
        self.update_particles();

        // Fade dash afterimages
        self.world.afterimages.retain_mut(|a| {
            if a.3 > 1 { a.3 -= 1; true } else { false }
        });

        // Clear room check
        let cur = self.world.cur_room;
        if !self.world.rooms[cur].cleared && self.world.enemies.iter().all(|e| !e.alive) {
            self.world.rooms[cur].cleared = true;
            if self.world.rooms[cur].kind == RoomKind::Boss {
                self.world.rooms[cur].floor_portal = true;
                // Boss drops a bonus relic pedestal too!
                let bonus_item = ItemId::ALL[self.world.rng.range(ItemId::ALL.len())];
                self.world.rooms[cur].pedestals.push(crate::rooms::Pedestal {
                    item: bonus_item,
                    x: 160.0,
                    y: 15.0 * 16.0,
                    taken: false,
                });
                self.world.score += 1000 * self.world.floor;
                self.world.banner = Some((
                    "BOSS DEFEATED!".into(),
                    "CLAIM RELIC -> ENTER PORTAL".into(),
                    0xFFD23F,
                    180,
                ));
                self.audio.trigger(Sfx::BossWin);
            } else {
                self.audio.trigger(Sfx::DoorOpen);
                // Small chance to drop a heart pickup
                if self.world.rng.range(100) < 40 {
                    self.world.pickups.push(Pickup {
                        x: 240.0,
                        y: 180.0,
                        vx: 0.0,
                        vy: -2.0,
                        heal: true,
                        life: 600,
                    });
                }
            }
        }

        self.audio.step_frame_stereo(true, in_boss)
    }

    fn fire_volley(&mut self, left: bool, right: bool, up: bool, down: bool, charged: bool) {
        let s = &self.world.stats;
        self.world.fire_cd = if charged { 8 } else { s.fire_cooldown };
        self.world.cast_anim = 7;

        // Determine aim angle (8-way with Sawblade Sigil, crisp horizontal otherwise!)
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

        let count = 1 + s.extra_shots as usize;
        let spread = 0.17f32;
        let dmg = s.damage + if charged { s.charge_bonus } else { 0 };
        let size = (s.shot_size + if charged { 5 } else { 0 }).min(14);
        let spd = s.shot_speed + if charged { 1.2 } else { 0.0 };
        let col = if charged {
            0xFFF09A
        } else if s.sawblade {
            0xE0F0FF
        } else if s.frost_level > 0 {
            0x6CE4FF
        } else {
            0xFFA233
        };

        for i in 0..count {
            let off = (i as f32 - (count as f32 - 1.0) * 0.5) * spread;
            let ang = base_ang + off;
            self.world.projectiles.push(Projectile {
                x: self.world.px + ang.cos() * 10.0,
                y: self.world.py - 12.0 + ang.sin() * 6.0,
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
                cluster: s.cluster_level,
                homing: s.homing_level,
                storm: s.storm_sparks,
                charged,
                life: 75,
                hit_ids: Vec::new(),
            });
        }

        // Storm Triplet bonus: mini upward wind sparks!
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
                    storm: 0,
                    charged: false,
                    life: 36,
                    hit_ids: Vec::new(),
                });
            }
        }

        // Chrono Pocket pulse: briefly slow enemies & enemy bullets!
        if s.chrono_level > 0 && self.world.tick % 45 < 10 {
            self.world.chrono_slow = (35 + s.chrono_level as u16 * 20).min(120) as u8;
        }

        self.audio.trigger(if charged { Sfx::ChargeRelease } else { Sfx::Cast });
    }

    fn tile_at(&self, tx: i32, ty: i32) -> RoomTile {
        let room = &self.world.rooms[self.world.cur_room];
        if tx < 0 || ty < 0 || tx >= ROOM_W as i32 || ty >= ROOM_H as i32 {
            return RoomTile::Solid;
        }
        // Locked doors act as solid walls until the room is cleared!
        if !room.cleared {
            if tx == 0 && (12..=14).contains(&ty) && room.door_l { return RoomTile::Solid; }
            if tx == ROOM_W as i32 - 1 && (12..=14).contains(&ty) && room.door_r { return RoomTile::Solid; }
            if ty <= 1 && (13..=16).contains(&tx) && room.door_u { return RoomTile::Solid; }
        }
        room.tiles[ty as usize * ROOM_W + tx as usize]
    }

    fn resolve_x(&mut self, hw: f32, h: f32) {
        let min_ty = ((self.world.py - h + 2.0) / TILE as f32).floor() as i32;
        let max_ty = ((self.world.py - 2.0) / TILE as f32).floor() as i32;
        let room = &self.world.rooms[self.world.cur_room];
        if self.world.vx > 0.0 {
            let tx = ((self.world.px + hw) / TILE as f32).floor() as i32;
            if tx >= ROOM_W as i32 && room.cleared && room.door_r {
                return; // allow crossing into right room!
            }
            for ty in min_ty..=max_ty {
                if self.tile_at(tx, ty) == RoomTile::Solid {
                    self.world.px = tx as f32 * TILE as f32 - hw;
                    self.world.vx = 0.0;
                    break;
                }
            }
        } else if self.world.vx < 0.0 {
            let tx = ((self.world.px - hw) / TILE as f32).floor() as i32;
            if tx < 0 && room.cleared && room.door_l {
                return;
            }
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
        if self.world.vy >= 0.0 {
            let ty = (self.world.py / TILE as f32).floor() as i32;
            for tx in min_tx..=max_tx {
                let t = self.tile_at(tx, ty);
                if t == RoomTile::Spike && self.world.dash_timer == 0 {
                    self.hurt_player();
                }
                if t == RoomTile::Solid
                    || (t == RoomTile::Platform && !drop_through && prev_y <= ty as f32 * TILE as f32 + 4.0)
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

    fn check_doors(&mut self) {
        let cur = self.world.cur_room;
        let (gx, gy) = (self.world.rooms[cur].gx, self.world.rooms[cur].gy);
        let target = if self.world.px < 4.0 && self.world.rooms[cur].door_l {
            Some((gx - 1, gy, SCREEN_W as f32 - 28.0, 15.0 * 16.0))
        } else if self.world.px > SCREEN_W as f32 - 4.0 && self.world.rooms[cur].door_r {
            Some((gx + 1, gy, 28.0, 15.0 * 16.0))
        } else if self.world.py < 22.0 && self.world.rooms[cur].door_u {
            Some((gx, gy - 1, 240.0, 14.5 * 16.0))
        } else if self.world.py > SCREEN_H as f32 - 6.0 && self.world.rooms[cur].door_d {
            Some((gx, gy + 1, 240.0, 44.0))
        } else {
            None
        };
        if let Some((nx, ny, sx, sy)) = target {
            if let Some(idx) = self.world.rooms.iter().position(|r| r.gx == nx && r.gy == ny) {
                self.enter_room(idx, sx, sy);
            }
        }
    }

    fn update_shield_orbs(&mut self) {
        let n = self.world.stats.shield_orbs;
        if n == 0 {
            return;
        }
        let radius = 26.0f32;
        let base_ang = self.world.tick as f32 * 0.09;
        let mut hit_enemies = Vec::new();
        for i in 0..n {
            let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
            let ox = self.world.px + ang.cos() * radius;
            let oy = self.world.py - 11.0 + ang.sin() * radius;
            // Destroy enemy bullets touching the Bramble Ring!
            self.world.projectiles.retain(|p| {
                p.friendly || ((p.x - ox).abs() > 8.0 || (p.y - oy).abs() > 8.0)
            });
            // Contact damage on enemies (occasional pulse)
            if self.world.tick % 18 == 0 {
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if e.alive && (e.x - ox).abs() < 14.0 && ((e.y - 10.0) - oy).abs() < 14.0 {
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
        let slow_mult = if self.world.chrono_slow > 0 { 0.4 } else { 1.0 };
        let px = self.world.px;
        let py = self.world.py;
        let mut shots = Vec::new();
        let mut hurt = false;

        for e in &mut self.world.enemies {
            if !e.alive { continue; }
            if e.hurt_flash > 0 { e.hurt_flash -= 1; }
            if e.chill > 0 { e.chill -= 1; }
            let spd = slow_mult * if e.chill > 0 { 0.5 } else { 1.0 };

            match e.kind {
                EnemyKind::HardHat => {
                    e.timer = e.timer.wrapping_add(1);
                    let cycle = e.timer % 120;
                    e.shielded = cycle < 52;
                    if !e.shielded {
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        e.x = (e.x + dir * 0.65 * spd).clamp(32.0, SCREEN_W as f32 - 32.0);
                        if cycle == 80 {
                            for dy in [-0.35f32, 0.0, 0.35] {
                                shots.push(Projectile {
                                    x: e.x + dir * 8.0,
                                    y: e.y - 9.0,
                                    vx: dir * 2.6,
                                    vy: dy * 2.2,
                                    damage: 1,
                                    size: 4,
                                    color: 0xFF7B42,
                                    friendly: false,
                                    bounces: 0,
                                    pierce: 0,
                                    sawblade: false,
                                    frost: false,
                                    cluster: 0,
                                    homing: 0,
                                    storm: 0,
                                    charged: false,
                                    life: 140,
                                    hit_ids: Vec::new(),
                                });
                            }
                        }
                    }
                }
                EnemyKind::Gargoyle => {
                    e.timer = e.timer.wrapping_add(1);
                    if e.timer >= 85 {
                        e.timer = 0;
                        let dx = px - e.x;
                        let dy = (py - 10.0) - (e.y - 12.0);
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        shots.push(Projectile {
                            x: e.x,
                            y: e.y - 12.0,
                            vx: (dx / len) * 2.9,
                            vy: (dy / len) * 2.9,
                            damage: 1,
                            size: 4,
                            color: 0xFF5A5A,
                            friendly: false,
                            bounces: 0,
                            pierce: 0,
                            sawblade: false,
                            frost: false,
                            cluster: 0,
                            homing: 0,
                            storm: 0,
                            charged: false,
                            life: 150,
                            hit_ids: Vec::new(),
                        });
                    }
                }
                EnemyKind::FlutterWisp => {
                    let dx = px - e.x;
                    let dy = (py - 18.0) - e.y;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    e.x += (dx / len) * 0.95 * spd;
                    e.y += (dy / len) * 0.72 * spd;
                }
                EnemyKind::HopSlime => {
                    e.vy += 0.25 * spd;
                    e.x = (e.x + e.vx * spd).clamp(28.0, SCREEN_W as f32 - 28.0);
                    e.y += e.vy * spd;
                    if e.y >= 15.0 * 16.0 {
                        e.y = 15.0 * 16.0;
                        let dir = if px < e.x { -1.0 } else { 1.0 };
                        e.vx = dir * 1.45;
                        e.vy = -4.9;
                    }
                }
                EnemyKind::IronSentinel => {
                    e.timer = e.timer.wrapping_add(1);
                    let dir = if px < e.x { -1.0 } else { 1.0 };
                    e.vy += 0.28 * spd;
                    e.y += e.vy * spd;
                    e.x = (e.x + e.vx * spd).clamp(40.0, SCREEN_W as f32 - 40.0);
                    if e.y >= 15.0 * 16.0 {
                        e.y = 15.0 * 16.0;
                        e.vy = 0.0;
                        e.vx *= 0.85;
                    }
                    if e.timer % 90 == 30 {
                        // Big classic boss leap across the arena!
                        e.vy = -6.8;
                        e.vx = dir * 2.8;
                    } else if e.timer % 90 == 65 {
                        // 3-way aimed spread volley!
                        let ang = ((py - 12.0) - (e.y - 22.0)).atan2(px - e.x);
                        for off in [-0.28f32, 0.0, 0.28] {
                            shots.push(Projectile {
                                x: e.x,
                                y: e.y - 22.0,
                                vx: (ang + off).cos() * 3.1,
                                vy: (ang + off).sin() * 3.1,
                                damage: 1,
                                size: 5,
                                color: 0xFF9C2A,
                                friendly: false,
                                bounces: 0,
                                pierce: 0,
                                sawblade: false,
                                frost: false,
                                cluster: 0,
                                homing: 0,
                                storm: 0,
                                charged: false,
                                life: 160,
                                hit_ids: Vec::new(),
                            });
                        }
                    }
                }
            }

            // Player contact damage (skipped during dash i-frames!)
            let (ehw, eh) = if e.kind == EnemyKind::IronSentinel { (18.0, 40.0) } else { (9.0, 16.0) };
            let ey_mid = if e.kind == EnemyKind::FlutterWisp { e.y } else { e.y - eh * 0.5 };
            if self.world.dash_timer == 0
                && (px - e.x).abs() < hw + ehw - 2.0
                && ((py - h * 0.5) - ey_mid).abs() < h * 0.5 + eh * 0.5 - 2.0
            {
                hurt = true;
            }
        }

        self.world.projectiles.extend(shots);
        if hurt {
            self.hurt_player();
        }
    }

    fn update_projectiles(&mut self) {
        let slow_mult = if self.world.chrono_slow > 0 { 0.45 } else { 1.0 };
        let mut alive = Vec::with_capacity(self.world.projectiles.len());
        let mut spawns = Vec::new();
        let mut hits: Vec<(usize, i32, bool)> = Vec::new();
        let mut deflected = false;
        let mut hurt = false;

        let projs = std::mem::take(&mut self.world.projectiles);
        for mut pr in projs {
            if pr.life == 0 { continue; }
            pr.life -= 1;

            // Gentle Seeker Wisp homing on friendly shots!
            if pr.friendly && pr.homing > 0 {
                let mut best: Option<(f32, f32, f32)> = None;
                for e in &self.world.enemies {
                    if !e.alive { continue; }
                    let ey = if e.kind == EnemyKind::FlutterWisp { e.y } else { e.y - 10.0 };
                    let dx = e.x - pr.x;
                    let dy = ey - pr.y;
                    let d2 = dx * dx + dy * dy;
                    if best.map_or(true, |(bd, _, _)| d2 < bd) {
                        best = Some((d2, dx, dy));
                    }
                }
                if let Some((d2, dx, dy)) = best {
                    if d2 > 4.0 {
                        let d = d2.sqrt();
                        let steer = 0.24 * pr.homing as f32;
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

            // Tile bounce check (Ricochet Rune / Frost Prism!)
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
                } else {
                    if pr.friendly && pr.cluster > 0 {
                        Self::spawn_cluster(&mut spawns, pr.x, pr.y, pr.damage, pr.cluster);
                    }
                    continue;
                }
            } else {
                pr.x = nx;
                pr.y = ny;
            }

            if pr.friendly {
                let mut remove = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive || pr.hit_ids.contains(&ei) { continue; }
                    let (ehw, eh) = if e.kind == EnemyKind::IronSentinel { (18.0, 40.0) } else { (10.0, 18.0) };
                    let ey_mid = if e.kind == EnemyKind::FlutterWisp { e.y } else { e.y - eh * 0.5 };
                    if (pr.x - e.x).abs() < ehw + pr.size as f32 * 0.5
                        && (pr.y - ey_mid).abs() < eh * 0.5 + pr.size as f32 * 0.5
                    {
                        if e.shielded && !pr.charged && !pr.sawblade {
                            deflected = true;
                            remove = true;
                        } else {
                            hits.push((ei, pr.damage, pr.frost));
                            pr.hit_ids.push(ei);
                            if pr.cluster > 0 {
                                Self::spawn_cluster(&mut spawns, pr.x, pr.y, pr.damage, pr.cluster);
                            }
                            if pr.pierce > 0 {
                                pr.pierce -= 1;
                            } else {
                                remove = true;
                            }
                        }
                        break;
                    }
                }
                if !remove { alive.push(pr); }
            } else if self.world.dash_timer == 0
                && (pr.x - self.world.px).abs() < 7.0 + pr.size as f32 * 0.5
                && (pr.y - (self.world.py - 10.0)).abs() < 10.0 + pr.size as f32 * 0.5
            {
                hurt = true;
            } else {
                alive.push(pr);
            }
        }

        self.world.projectiles = alive;
        self.world.projectiles.extend(spawns);
        if deflected { self.audio.trigger(Sfx::Deflect); }
        for (ei, dmg, frost) in hits {
            self.damage_enemy(ei, dmg, frost);
        }
        if hurt { self.hurt_player(); }
    }

    fn spawn_cluster(out: &mut Vec<Projectile>, x: f32, y: f32, base_dmg: i32, level: u8) {
        let count = (2 + level as usize * 2).min(6);
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU + 0.4;
            out.push(Projectile {
                x,
                y,
                vx: ang.cos() * 3.8,
                vy: ang.sin() * 3.8,
                damage: (base_dmg / 2).max(1),
                size: 3,
                color: 0xFF4F5E,
                friendly: true,
                bounces: 0,
                pierce: 0,
                sawblade: false,
                frost: false,
                cluster: 0, // prevent infinite chain!
                homing: 0,
                storm: 0,
                charged: false,
                life: 16,
                hit_ids: Vec::new(),
            });
        }
    }

    fn damage_enemy(&mut self, idx: usize, dmg: i32, frost: bool) {
        let mut killed = None;
        if let Some(e) = self.world.enemies.get_mut(idx) {
            if !e.alive { return; }
            e.hp -= dmg;
            e.hurt_flash = 5;
            if frost { e.chill = 90; }
            if e.hp <= 0 {
                e.alive = false;
                killed = Some((e.x, e.y - 10.0, e.kind == EnemyKind::IronSentinel));
            }
        }
        if let Some((ex, ey, is_boss)) = killed {
            self.world.score += if is_boss { 500 } else { 100 };
            self.world.shake = if is_boss { 10 } else { 3 };
            self.world.hitstop = if is_boss { 6 } else { 2 };
            self.audio.trigger(Sfx::Kill);
            self.spawn_burst(ex, ey, 0xFFA233, if is_boss { 28 } else { 10 });
            self.spawn_burst(ex, ey, 0xFFE26A, if is_boss { 16 } else { 5 });
        } else {
            self.audio.trigger(Sfx::Hit);
        }
    }

    fn update_pickups(&mut self) {
        let px = self.world.px;
        let py = self.world.py;
        let mut healed = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in self.world.pickups.drain(..) {
            if pk.life == 0 { continue; }
            pk.life -= 1;
            pk.vy = (pk.vy + 0.25).min(5.0);
            pk.y += pk.vy;
            if pk.y >= 15.0 * 16.0 { pk.y = 15.0 * 16.0; pk.vy = 0.0; }
            if (pk.x - px).abs() < 14.0 && (pk.y - (py - 8.0)).abs() < 18.0 {
                if pk.heal { healed += 2; }
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        if healed > 0 {
            self.world.hp = (self.world.hp + healed).min(self.world.stats.max_hp);
            self.audio.trigger(Sfx::Pickup);
        }
    }

    fn hurt_player(&mut self) {
        if self.world.hurt_timer > 0 || self.world.mode != Mode::Playing { return; }
        self.world.hp -= 1;
        self.world.hurt_timer = 55;
        self.world.vy = -3.8;
        self.world.shake = 5;
        if self.world.hp <= 0 {
            self.world.hp = 0;
            self.world.mode = Mode::Dead;
            self.audio.trigger(Sfx::Death);
            self.spawn_burst(self.world.px, self.world.py - 10.0, 0xFFA233, 20);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.px, self.world.py - 10.0, 0xFF7B7B, 8);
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

    pub fn render(&mut self) {
        let fb = &mut self.fb;
        let sx_off = if self.world.shake > 0 { ((self.world.tick as i32 * 7) % 5) - 2 } else { 0 };
        let sy_off = if self.world.shake > 0 { ((self.world.tick as i32 * 13) % 5) - 2 } else { 0 };
        let room = &self.world.rooms[self.world.cur_room];

        // Warm indigo-slate dungeon backdrop so the orange-robed mage pops instantly!
        for y in 0..SCREEN_H {
            let t = y as u32;
            let bg_tint = match room.kind {
                RoomKind::Boss => (38 + t / 12, 18 + t / 24, 34 + t / 16),
                RoomKind::Treasure => (26 + t / 16, 26 + t / 18, 48 + t / 12),
                _ => (20 + t / 18, 22 + t / 18, 42 + t / 10),
            };
            let col = (bg_tint.0 << 16) | (bg_tint.1 << 8) | bg_tint.2;
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill(col);
        }

        // Subtle stone brick wall columns
        for bx in (0..SCREEN_W as i32).step_by(48) {
            fill_rect_alpha(fb, bx + sx_off, 32, 6, SCREEN_H as i32 - 48, 0x0C0A14, 90);
        }

        // Tilemap
        for ty in 0..ROOM_H as i32 {
            for tx in 0..ROOM_W as i32 {
                let t = room.tiles[ty as usize * ROOM_W + tx as usize];
                let x = tx * TILE + sx_off;
                let y = ty * TILE + sy_off;
                match t {
                    RoomTile::Solid => {
                        fill_rect(fb, x, y, TILE, TILE, 0x3A3352);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, TILE - 2, 0x4E466E);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, 0x6A618F);
                        stroke_rect(fb, x, y, TILE, TILE, 0x1E192E);
                    }
                    RoomTile::Platform => {
                        fill_rect(fb, x, y, TILE, 6, 0x261E36);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, 0xC98D49);
                        fill_rect(fb, x + 1, y + 4, TILE - 2, 1, 0x7A4B24);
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

        // Locked door barrier bars
        if !room.cleared {
            let bar = if (self.world.tick / 8) % 2 == 0 { 0xFFA233 } else { 0xFFE26A };
            if room.door_l { fill_rect(fb, sx_off, 12 * TILE + sy_off, 6, 3 * TILE, bar); }
            if room.door_r { fill_rect(fb, (ROOM_W as i32 - 1) * TILE + 10 + sx_off, 12 * TILE + sy_off, 6, 3 * TILE, bar); }
            if room.door_u { fill_rect(fb, 13 * TILE + sx_off, 16 + sy_off, 4 * TILE, 6, bar); }
        }

        // Floor exit portal after boss defeat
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
        }

        // Treasure / Starter Pedestals
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + sx_off, p.y as i32 + sy_off, p.item, self.world.tick);
                if (self.world.px - p.x).abs() < 44.0 {
                    let name = p.item.name();
                    draw_text_shadow(fb, p.x as i32 - (name.len() as i32 * 3) + sx_off, p.y as i32 - 48 + sy_off, name, p.item.color(), 1);
                }
            }
        }

        // Dash afterimages
        for &(ax, ay, fr, life) in &self.world.afterimages {
            fill_rect_alpha(fb, ax as i32 - 6 + sx_off, ay as i32 - 20 + sy_off, 12, 20, if fr { 0xFFA233 } else { 0xFF7B29 }, life as u32 * 18);
        }

        // Pickups
        for pk in &self.world.pickups {
            let x = pk.x as i32 + sx_off;
            let y = pk.y as i32 - 5 + sy_off;
            fill_rect(fb, x - 4, y - 4, 8, 8, 0x170E1A);
            fill_rect(fb, x - 3, y - 3, 6, 6, 0xFF5A8A);
            put_px(fb, x - 2, y - 2, 0xFFFFFF);
        }

        // Enemies
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + sx_off;
            let ey = e.y as i32 + sy_off;
            let ch = e.chill > 0 || self.world.chrono_slow > 0;
            match e.kind {
                EnemyKind::HardHat => draw_hardhat(fb, ex, ey, e.shielded, ch, self.world.tick),
                EnemyKind::Gargoyle => draw_gargoyle(fb, ex, ey, self.world.px >= e.x, ch, e.timer as u8),
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, ch, self.world.tick),
                EnemyKind::HopSlime => draw_slime(fb, ex, ey, e.vy, ch),
                EnemyKind::IronSentinel => {
                    draw_iron_sentinel(fb, ex, ey, ch, e.hurt_flash > 0, self.world.tick);
                    // Classic Mega Man vertical boss HP bar on the right!
                    let max_h = 84;
                    let fill_h = ((e.hp.max(0) * max_h) / e.max_hp.max(1)).min(max_h);
                    fill_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0x101321);
                    stroke_rect(fb, SCREEN_W as i32 - 22, 68, 10, max_h + 4, 0xFFE26A);
                    fill_rect(fb, SCREEN_W as i32 - 20, 70 + (max_h - fill_h), 6, fill_h, 0xFF5A5A);
                }
            }
        }

        // Projectiles
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + sx_off;
            let y = pr.y as i32 + sy_off;
            let sz = pr.size;
            if pr.sawblade {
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

        // Amber Mage!
        if self.world.mode != Mode::Dead {
            let charge_lv = if self.world.charge_ticks >= 32 { 2 } else if self.world.charge_ticks >= 12 { 1 } else { 0 };
            draw_amber_mage(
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
                self.world.tick,
            );
            // Orbiting Bramble Ring shields!
            let n = self.world.stats.shield_orbs;
            let base_ang = self.world.tick as f32 * 0.09;
            for i in 0..n {
                let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
                let ox = (self.world.px + ang.cos() * 26.0) as i32 + sx_off;
                let oy = (self.world.py - 11.0 + ang.sin() * 26.0) as i32 + sy_off;
                fill_rect(fb, ox - 4, oy - 4, 8, 8, 0x170E1A);
                fill_rect(fb, ox - 3, oy - 3, 6, 6, 0x57E37A);
                put_px(fb, ox - 1, oy - 1, 0xE8FFE8);
            }
        }

        // Particles
        for pt in &self.world.particles {
            fill_rect(fb, pt.x as i32 + sx_off, pt.y as i32 + sy_off, pt.size, pt.size, pt.color);
        }

        // Top HUD (HP + Relic strip + Mini-map!)
        if self.world.mode != Mode::Title {
            // HP pips
            fill_rect_alpha(fb, 6, 4, 240, 22, 0x0B0814, 185);
            stroke_rect(fb, 6, 4, 240, 22, 0xE6641A);
            for i in 0..self.world.stats.max_hp.min(16) {
                let col = if i < self.world.hp { 0xFFA233 } else { 0x261B33 };
                fill_rect(fb, 12 + i * 7, 9, 5, 11, col);
                if i < self.world.hp { put_px(fb, 13 + i * 7, 10, 0xFFF2A6); }
            }
            draw_text_shadow(fb, 132, 11, &format!("F{}  {}", self.world.floor, self.world.score), 0xFFE26A, 1);

            // Mini-map top-right (classic Isaac!)
            let mm_x = SCREEN_W as i32 - 58;
            let mm_y = 6;
            fill_rect_alpha(fb, mm_x - 4, mm_y - 2, 56, 42, 0x0B0814, 185);
            stroke_rect(fb, mm_x - 4, mm_y - 2, 56, 42, 0x6A618F);
            for (ri, r) in self.world.rooms.iter().enumerate() {
                let rx = mm_x + (r.gx + 3) * 7;
                let ry = mm_y + (r.gy + 2) * 7;
                let col = if ri == self.world.cur_room {
                    0xFFFFFF
                } else if r.kind == RoomKind::Boss {
                    0xFF5A5A
                } else if r.kind == RoomKind::Treasure {
                    0xFFE26A
                } else if r.visited {
                    0x7CF3FF
                } else {
                    0x3E3554
                };
                fill_rect(fb, rx, ry, 5, 5, col);
            }

            // Collected Relic icon strip along top center-left below HP bar
            for (idx, &it) in self.world.items.iter().take(16).enumerate() {
                draw_item_icon(fb, 8 + idx as i32 * 12, 34, it);
            }

            // Floating Item / Floor banner
            if let Some((ref t1, ref t2, col, _)) = self.world.banner {
                fill_rect_alpha(fb, 130, 52, 220, 32, 0x0B0814, 200);
                stroke_rect(fb, 130, 52, 220, 32, col);
                draw_text_shadow(fb, 240 - (t1.len() as i32 * 3), 58, t1, col, 1);
                draw_text_shadow(fb, 240 - (t2.len() as i32 * 3), 70, t2, 0xECFCFF, 1);
            }
        }

        // F8 Hitbox & Stats overlay
        if self.show_debug {
            stroke_rect(fb, self.world.px as i32 - 6, self.world.py as i32 - 20, 12, 20, 0x00FF88);
            for e in &self.world.enemies {
                if !e.alive { continue; }
                let (ehw, eh) = if e.kind == EnemyKind::IronSentinel { (18, 40) } else { (10, 18) };
                stroke_rect(fb, e.x as i32 - ehw, e.y as i32 - eh, ehw * 2, eh, 0xFF4466);
            }
            let s = &self.world.stats;
            draw_text(
                fb,
                8,
                SCREEN_H as i32 - 12,
                &format!("DMG:{} CD:{} SHOT:+{} BNC:{} PRC:{} ORB:{} REW:{}", s.damage, s.fire_cooldown, s.extra_shots, s.bounces, s.pierce, s.shield_orbs, self.rewind.len()),
                0x88FFCC,
                1,
            );
        }

        // Title / Dead overlays
        match self.world.mode {
            Mode::Title => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x090612, 135);
                draw_amber_mage(fb, SCREEN_W as i32 / 2, 138, true, true, false, false, true, false, 2, self.world.tick);
                draw_text_shadow(fb, 114, 42, "AMBER MAGE", 0xFFA233, 4);
                draw_text_shadow(fb, 128, 78, "ARCANE RELICS  //  MEGA-ROGUELIKE", 0xFFE26A, 1);
                if (self.world.tick / 24) % 2 == 0 {
                    draw_text_shadow(fb, 136, 174, "PRESS START / ENTER / Z", 0x7CF3FF, 1);
                }
                draw_text_shadow(fb, 78, 204, "ARROWS/DPAD: MOVE   Z/SPACE: JUMP   X/J: CAST", 0xECFCFF, 1);
                draw_text_shadow(fb, 86, 220, "SHIFT/R1: DASH   L2/BKSP: REWIND   F8: STATS", 0xFFA233, 1);
                draw_text_shadow(fb, 132, 236, "M: MUSIC   F6: STEREO   R: NEW RUN", 0x9C94B8, 1);
            }
            Mode::Dead => {
                fill_rect_alpha(fb, 112, 92, 256, 76, 0x0B0814, 215);
                stroke_rect(fb, 112, 92, 256, 76, 0xFF5A5A);
                draw_text_shadow(fb, 148, 106, "FALL OF MAGE", 0xFF7B7B, 2);
                draw_text_shadow(fb, 136, 130, &format!("FLOOR {}  |  SCORE {}  |  RELICS {}", self.world.floor, self.world.score, self.world.items.len()), 0xFFE26A, 1);
                draw_text_shadow(fb, 136, 148, "ENTER/A: NEW RUN  |  L2: REWIND", 0xECFCFF, 1);
            }
            Mode::Playing => {}
        }
    }
}
