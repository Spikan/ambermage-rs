//! Core simulation state types for THE CUBE — Act 1: The Ashen Belfry.
//! Low-skill-floor Quick-Tap Ice Tackle + Hold 360° Aimed Launch + Single-Side Triangular Frost Spikes.

use crate::items::{ItemId, Stats};
use crate::rooms::EnemyKind;
use crate::world::WorldRoom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    ConfirmOverwrite,
    DashTutorial,
    Playing,
    PauseMenu,
    StatsView,
    Paused, // World Map
    Dead,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputDevice {
    #[default]
    KeyboardMouse,
    Xbox,
    PlayStation,
    Touch,
}

impl InputDevice {
    pub fn from_id(id: u8) -> Self {
        match id {
            1 => Self::Xbox,
            2 => Self::PlayStation,
            3 => Self::Touch,
            _ => Self::KeyboardMouse,
        }
    }

    pub fn up(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Up",
            Self::Xbox | Self::PlayStation => "D-Up",
            Self::Touch => "Up",
        }
    }

    pub fn nav_vertical(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Up/Down/Wheel",
            Self::Xbox | Self::PlayStation => "D-Pad",
            Self::Touch => "Up/Down",
        }
    }

    pub fn jump(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Jump",
        }
    }

    pub fn jump_wide(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z / Space",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Jump",
        }
    }

    pub fn dash(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "X",
            Self::Xbox => "X",
            Self::PlayStation => "Square",
            Self::Touch => "Dash",
        }
    }

    pub fn back(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "X",
            Self::Xbox => "B",
            Self::PlayStation => "Circle",
            Self::Touch => "Back",
        }
    }

    pub fn confirm(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z",
            Self::Xbox => "A",
            Self::PlayStation => "X",
            Self::Touch => "Tap",
        }
    }

    pub fn confirm_pair(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Enter/Z",
            Self::Xbox => "Menu/A",
            Self::PlayStation => "Opt/X",
            Self::Touch => "Jump",
        }
    }

    pub fn map(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Tab",
            Self::Xbox => "View",
            Self::PlayStation => "Share",
            Self::Touch => "Map",
        }
    }

    pub fn pause(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Enter",
            Self::Xbox => "Menu",
            Self::PlayStation => "Options",
            Self::Touch => "Menu",
        }
    }

    pub fn spikes(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "C",
            Self::Xbox => "LB",
            Self::PlayStation => "L1",
            Self::Touch => "Spikes",
        }
    }

    pub fn skate_dirs(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "L/R",
            Self::Xbox | Self::PlayStation => "Stick",
            Self::Touch => "Pad",
        }
    }

    pub fn tutorial_tap_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse | Self::Xbox => "TAP X",
            Self::PlayStation => "TAP SQ",
            Self::Touch => "SWIPE",
        }
    }

    pub fn tutorial_hold_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse | Self::Xbox => "HOLD X",
            Self::PlayStation => "HOLD SQ",
            Self::Touch => "HOLD",
        }
    }

    pub fn tutorial_skate_chip(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "DOWN",
            Self::Xbox => "D-DOWN",
            Self::PlayStation => "D-DOWN",
            Self::Touch => "DOWN",
        }
    }

    pub fn tutorial_tap_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Quick tap X or Left-Click to dash through enemies.",
            Self::Xbox => "Quick tap B or RT to dash through enemies.",
            Self::PlayStation => "Quick tap Circle or R2 to dash through enemies.",
            Self::Touch => "Swipe quickly on screen to dash through enemies.",
        }
    }

    pub fn tutorial_hold_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Hold X or Left-Click to slow time, aim, and release.",
            Self::Xbox => "Hold B or RT to slow time, aim, and release.",
            Self::PlayStation => "Hold Circle or R2 to slow time, aim, and release.",
            Self::Touch => "Drag on screen to slow time, aim, and release.",
        }
    }

    pub fn tutorial_skate_hint(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::Xbox => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::PlayStation => "Slopes accelerate you automatically — hold Down to dive faster.",
            Self::Touch => "Slopes accelerate you automatically — hold Down to dive faster.",
        }
    }

    pub fn tutorial_begin_prompt(self) -> &'static str {
        match self {
            Self::KeyboardMouse => "Z / Enter / Click to begin",
            Self::Xbox => "A / Menu to begin",
            Self::PlayStation => "X / Options to begin",
            Self::Touch => "Tap Jump to begin",
        }
    }
}

/// Which single cardinal face of The Cube deploys triangular Frost Spikes!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpikeFace {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Cube,
    Ashton,
    Merchant,
    Tablet,
}

#[derive(Debug, Clone)]
pub struct Dialogue {
    pub speaker: Speaker,
    pub page_speakers: Vec<Speaker>,
    pub pages: Vec<String>,
    pub page_idx: usize,
    pub char_idx: usize,
    pub char_tick: u8,
}

impl Dialogue {
    pub fn current_text(&self) -> &str {
        self.pages.get(self.page_idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn current_speaker(&self) -> Speaker {
        self.page_speakers
            .get(self.page_idx)
            .copied()
            .unwrap_or(self.speaker)
    }

    pub fn is_page_done(&self) -> bool {
        self.char_idx >= self.current_text().chars().count()
    }
}

/// Hanging gothic Tarnished Bell — rings on impact, bounces cleanly & refreshes mid-air launch!
#[derive(Debug, Clone)]
pub struct Bumper {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub hit_flash: u8,
}

/// Heavy dark Iron-Rime Barrier — shattered only by slamming with active Frost Spikes (no text numbers!).
#[derive(Debug, Clone)]
pub struct RimeBarrier {
    pub id: u8,
    pub x: f32,
    pub y: f32, // bottom edge
    pub w: f32,
    pub h: f32,
    pub broken: bool,
    pub shake: u8,
}

/// Brass Shortcut Lever — hit with Tackle or Launch to permanently open a looping Iron Portcullis!
#[derive(Debug, Clone)]
pub struct GateLever {
    pub x: f32,
    pub y: f32, // bottom edge
    pub flag_id: u8,
}

#[derive(Debug, Clone)]
pub struct RuneTablet {
    pub x: f32,
    pub y: f32,
    pub flag_bit: u8,
    pub inscription: &'static str,
    pub cube_lines: Vec<&'static str>,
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
    pub facing_right: bool,
    pub timer: u16,
    pub telegraph: bool,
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

/// Player position, movement, combat, sliding & frost-spike runtime state.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub px: f32,
    pub py: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing_right: bool,
    pub on_ground: bool,
    pub coyote: u8,
    pub jump_buf: u8,
    pub hurt_timer: u8,
    pub hp: i32,
    pub soul_hp: i32,
    pub spikes_out: bool,
    pub spike_face: SpikeFace,
    pub clinging_wall: i8, // -1=left wall, 1=right wall, 2=ceiling, 0=free
    // --- Hold-to-Slick Glide + Quick-Tap Dash + Hold 360° Aimed Launch (Ice Cube Power) ---
    pub skating: bool,
    pub last_tap_dir: i8, // -1 = Left, 1 = Right
    pub tap_window: u8,
    pub skid_timer: u8,
    pub slide_timer: u8,       // >0 while tackling or launching (armored collision body!)
    pub is_heavy_launch: bool, // false = quick tackle (1 dmg), true = aimed launch (2 dmg)
    pub slide_cd: u8,
    pub hold_charge: u8,       // <8f on release = instant Quick-Tap Tackle; >=8f = enters Bullet-Time Aim!
    pub aiming: bool,
    pub aim_dx: f32,
    pub aim_dy: f32,
    pub aim_ticks: u16,
    pub air_launches_left: u8, // 1 per ground/wall touch; refreshed by Tarnished Bells & Censer Wisps!
    pub bell_pitch_step: u8,   // Musical ascending bell pitch only (no combo damage mechanic)
    pub squash: f32,
    pub visual_angle: f32,
    pub spin_timer: u8,
    pub shade_glint: u8,
    pub enemy_hit_cd: u8,
    pub wall_hit_cd: u8,
}

/// Persistent world progression flags, inventory & run stats.
#[derive(Debug, Clone)]
pub struct ProgressState {
    pub shrine_room: usize,
    pub shop_bought: u8,
    pub gates_open: u8,
    pub broken_crystals_mask: u32,
    pub spikes_unlocked: bool,
    pub powers: std::collections::BTreeSet<String>,
    pub bosses_defeated: u8,
    pub seen_flags: u16,
    pub ashton_seen: u8,
    pub biomes_discovered: u8,
    pub deaths: u32,
    pub gold: u32,
    pub items: Vec<ItemId>,
    pub stats: Stats,
}

/// Menu cursors, overlays & deferred menu actions.
#[derive(Debug, Clone)]
pub struct MenuState {
    pub title_cursor: u8,
    pub pause_cursor: u8,
    pub overwrite_cursor: u8,
    pub show_controls: bool,
    pub tutorial_tick: u16,
    pub pending_wheel: i8, // -1 = up, +1 = down (consumed by menu navigation)
    pub pending_menu_confirm: bool,
    pub pending_menu_cancel: bool,
    pub pending_start_new: bool,
    pub pending_continue: bool,
}

/// Edge-detection input cache, analog stick & mouse cursor state.
#[derive(Debug, Clone)]
pub struct InputTracker {
    pub prev_a: bool,
    pub prev_b: bool,
    pub prev_c: bool,
    pub prev_up: bool,
    pub prev_down: bool,
    pub prev_left: bool,
    pub prev_right: bool,
    pub prev_start: bool,
    pub prev_map: bool,
    pub prev_cancel: bool,
    pub prev_escape: bool,
    pub input_device: InputDevice,
    pub analog_x: f32,
    pub analog_y: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_visible: bool,
}

/// Screen transitions, juice timers & transient VFX pools.
#[derive(Debug, Clone)]
pub struct FxState {
    pub particles: Vec<Particle>,
    pub dmg_pops: Vec<DamagePop>,
    pub afterimages: Vec<(f32, f32, u8, u32)>,
    pub shockwaves: Vec<(f32, f32, u8, u32)>,
    pub banner: Option<(String, String, u32, u16)>,
    pub biome_card: Option<(u32, u16)>,
    pub room_toast: u16,
    pub hitstop: u8,
    pub shake: u8,
    pub fade_alpha: i32,
    pub fade_dir: i8,
    pub boss_drop_timer: u8,
    pub room_grace: u8,
}

#[derive(Debug, Clone)]
pub struct WorldState {
    pub mode: Mode,
    pub tick: u32,
    pub run_ticks: u32,
    pub rooms: Vec<WorldRoom>,
    pub cur_room: usize,
    pub cam_x: f32,
    pub cam_y: f32,
    pub dialogue: Option<Dialogue>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub player: PlayerState,
    pub progress: ProgressState,
    pub menu: MenuState,
    pub input: InputTracker,
    pub fx: FxState,
}
