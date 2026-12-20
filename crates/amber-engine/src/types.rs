//! Core simulation state types for THE CUBE (pure-collision ricochet + 45° Ice Prism!).

use crate::items::{ItemId, Stats};
use crate::rooms::EnemyKind;
use crate::world::WorldRoom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    ConfirmOverwrite,
    Playing,
    PauseMenu,
    StatsView,
    Paused, // World Map
    Dead,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Cube,
    Merchant,
    Tablet,
}

#[derive(Debug, Clone)]
pub struct Dialogue {
    pub speaker: Speaker,
    pub pages: Vec<String>,
    pub page_idx: usize,
    pub char_idx: usize,
    pub char_tick: u8,
    pub on_finish_boss_intro: bool,
}

impl Dialogue {
    pub fn current_text(&self) -> &str {
        self.pages.get(self.page_idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn is_page_done(&self) -> bool {
        self.char_idx >= self.current_text().chars().count()
    }
}

#[derive(Debug, Clone)]
pub struct Bumper {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub hit_flash: u8,
}

#[derive(Debug, Clone)]
pub struct CrystalWall {
    pub id: u8, // persistent bit index in MetaSave::broken_crystals_mask
    pub x: f32,
    pub y: f32, // bottom edge
    pub w: f32,
    pub h: f32,
    pub req_combo: u8,
    pub broken: bool,
    pub shake: u8,
}

#[derive(Debug, Clone)]
pub struct RuneTablet {
    pub x: f32,
    pub y: f32, // bottom edge
    pub flag_bit: u8,
    pub lines: Vec<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct PlacedPrism {
    pub x: f32,
    pub y: f32,
    pub slope: i8, // 1 = '/' (right->up, up->right, left->down), -1 = '\' (left->up, up->left, right->down)
    pub flash: u8,
    pub cooldown: u8,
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
    pub stagger: u8,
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
    pub life: u16,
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
    pub broken_crystals_mask: u32,
    pub prism_unlocked: bool,
    pub bosses_defeated: u8,
    pub seen_flags: u8, // 0=awakened, 1=tablet, 2=merchant, 3=boss1 intro, 4=moved, 5=slid, 6=jumped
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
    pub hurt_timer: u8,
    pub hp: i32,
    pub soul_hp: i32,
    pub gold: u32,
    pub deaths: u32,
    pub items: Vec<ItemId>,
    pub stats: Stats,

    // --- Pure-Collision Ricochet & 45° Ice Prism physics! ---
    pub slide_timer: u8,      // >0 while The Cube is a lethal ricochet projectile!
    pub slide_cd: u8,
    pub aiming: bool,         // true while holding SLIDE to aim trajectory ray!
    pub aim_dx: f32,          // normalized 360° or 8-way aim direction
    pub aim_dy: f32,
    pub analog_x: f32,        // continuous analog stick (-1.0..=1.0)
    pub analog_y: f32,
    pub aim_ticks: u16,       // bullet-time meter while aiming
    pub bounce_combo: u8,     // climbs 1 -> 2 -> 3 -> 4+ with every wall/bumper/enemy/prism bounce!
    pub max_combo: u8,
    pub combo_decay: u8,
    pub revector_left: bool,  // 1 crisp mid-slide directional redirect per ground touch!
    pub prism: Option<PlacedPrism>,
    pub squash: f32,          // visual squash/stretch (0 = normal, >0 = tall stretch, <0 = flat squash)
    pub shade_glint: u8,      // sunglasses flash timer!
    pub enemy_hit_cd: u8,     // prevents hitting same enemy twice on a single overlap frame
    pub wall_hit_cd: u8,

    // --- Cinematic opening & boss drop-in ---
    pub fade_alpha: i32,      // 0 = clear, 256 = solid black
    pub fade_dir: i8,         // -1 fading in, +1 fading out, 0 idle
    pub pending_start_new: bool,
    pub pending_continue: bool,
    pub boss_drop_timer: u8,  // in-arena drop-in entrance (NO arcade VS screen!)
    pub dialogue: Option<Dialogue>,

    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub dmg_pops: Vec<DamagePop>,
    pub afterimages: Vec<(f32, f32, u8, u32)>,
    pub shockwaves: Vec<(f32, f32, u8, u32)>,
    pub banner: Option<(String, String, u32, u16)>,
    pub biome_card: Option<(u32, u16)>,
    pub biomes_discovered: u8,
    pub room_toast: u16,
    pub hitstop: u8,
    pub shake: u8,

    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_c: bool,
    pub prev_up: bool,
    pub prev_down: bool,
    pub prev_start: bool,
    pub prev_map: bool,
    pub title_cursor: u8,
    pub show_controls: bool,
    pub pause_cursor: u8,
    pub overwrite_cursor: u8,
    pub room_grace: u8,
}
