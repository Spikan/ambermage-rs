//! Core simulation state types for Amber Mage Metroidvania (lean & dead-code free).

use crate::items::{ItemId, Stats};
use crate::rooms::EnemyKind;
use crate::world::WorldRoom;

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
pub enum SlashDir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone)]
pub struct SlashArc {
    pub dir: SlashDir,
    pub timer: u8,
    pub hit_ids: Vec<usize>,
    pub pogoed: bool,
}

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
    pub frost: bool,
    pub spark: bool,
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

#[derive(Debug, Clone)]
pub struct Transition {
    pub dx: i32,
    pub dy: i32,
    pub frame: u8,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
    pub tick: u32,
    pub run_ticks: u32,
    pub rooms: Vec<WorldRoom>,
    pub cur_room: usize,
    pub shrine_room: usize,
    pub shop_bought: u8,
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
    pub slash_cd: u8,
    pub slash: Option<SlashArc>,
    pub cast_anim: u8,
    pub charge_ticks: u16,
    pub hurt_timer: u8,
    pub hp: i32,
    pub soul_hp: i32,
    pub spell_charges: u8,
    pub nova_soul: u8, // 0..10 earned by landing spells & staff slashes!
    pub gold: u32,
    pub deaths: u32,
    pub items: Vec<ItemId>,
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
    pub prev_slash: bool,
    pub prev_start: bool,
    pub prev_map: bool,
    pub title_cursor: u8,
    pub show_controls: bool,
    pub pause_cursor: u8,
    pub room_grace: u8,
}

impl WorldState {
    pub fn seals_count(&self) -> u32 {
        (self.seals & 0b111).count_ones()
    }
}
