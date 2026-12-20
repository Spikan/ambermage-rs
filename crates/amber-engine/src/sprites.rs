//! Moody atmospheric pixel-art sprites for Amber Mage (Dead Cells / Hollow Knight vibe):
//! - ~32 px tall Amber Mage with indexed pixel-art hat, layered flowing cloak, glowing eyes,
//!   and an angled levitating crystal staff that physically swings during slashes!
//! - Detailed Merchant pilgrim with hanging brass lantern, draped stall & glowing flasks
//! - Rounded, expressive enemies with clear anticipation/telegraph poses
//! - Towering cathedral Bosses (~48–56 px) with rim lighting, capes, wings & halos
//! - Ornate arched doors with Boss skull & Treasure crown emblems.

use crate::font::{draw_text_shadow, fill_rect, put_px};
use crate::gfx::{
    draw_line, draw_ring, draw_sprite, fill_circle, fill_ellipse_alpha, put_px_add, radial_glow,
};
use crate::items::draw_item_icon;
use crate::rooms::{PedestalKind, RoomKind};
use crate::types::SlashDir;

// Chromatic dark ink (never pure dead black — keeps moody shadows rich & warm!)
const INK: u32 = 0x160C1C;
const ROBE_RIM: u32 = 0xFFD573;   // warm top rim highlight
const ROBE_HI: u32 = 0xFF9E3B;    // amber saffron light
const ROBE_MID: u32 = 0xD9531A;   // rich tangerine cloak
const ROBE_DEEP: u32 = 0x8C2612;  // deep burnt-orange fold
const ROBE_DARK: u32 = 0x541319;  // interior shadow
const HAT_BAND: u32 = 0x4C2454;   // plum-violet contrast band
const GOLD: u32 = 0xFFE27A;       // brass buckle & rune trim
const FACE_VOID: u32 = 0x12091B;  // shadowed hood interior
const BOOT: u32 = 0x331B1C;
const WOOD: u32 = 0x6E3E22;
const WOOD_HI: u32 = 0xB87344;

// Amber Mage torso + wide-brimmed sweeping bent hat (28×30 indexed sprite, facing right!)
// Legend:
//   o = chromatic dark ink
//   R = rim highlight, H = robe hi, M = robe mid, D = robe deep, S = interior shadow
//   B = plum hat band, G = gold buckle/hem, F = shadowed face, E = glowing eye, K = boot
const MAGE_IDLE: &[&str] = &[
    "...oo.......................",
    "..oMo.......................",
    ".oMMooo.....................",
    ".oDoHMo.....................",
    "..ooRHMMo...................",
    "....oRHHMo..................",
    ".....oRHMMo.................",
    "....oRHHMMDo................",
    "...oRHHMMMDDo...............",
    "..oRHHMMMMDDo...............",
    "..oBBBBGGBBBo...............",
    ".oRHHHMMMDDo................",
    "oRHHHHHHHHMMMo..............",
    ".ooodFFFFFdooo..............",
    "....oFFEFFEo................",
    "....oFFFFFDo................",
    "...oRHHHHHMo................",
    "..oRHHMMMHHDo...............",
    ".oDHHMMBGMMMo...............",
    ".oDMHMMMMMMDo...............",
    "..oDMMMMMMMDo...............",
    "..oDHMMBGGMDo...............",
    "..oDDHMMMMDDo...............",
    "..oDDHHMMMDDDo..............",
    "..oDHHMMMMDDDo..............",
    "..oDHHMMMDDDo...............",
    "..oDGGGGGGDDo...............",
    "...oSDo..oSDo...............",
    "...oKDo..oKDo...............",
    "...ooo....ooo...............",
];

const MAGE_RUN_A: &[&str] = &[
    "...oo.......................",
    "..oMo.......................",
    ".oMMooo.....................",
    ".oDoHMo.....................",
    "..ooRHMMo...................",
    "....oRHHMo..................",
    ".....oRHMMo.................",
    "....oRHHMMDo................",
    "...oRHHMMMDDo...............",
    "..oRHHMMMMDDo...............",
    "..oBBBBGGBBBo...............",
    ".oRHHHMMMDDo................",
    "oRHHHHHHHHMMMo..............",
    ".ooodFFFFFdooo..............",
    "....oFFEFFEo................",
    "....oFFFFFDo................",
    "..oRHHHHHHMo................",
    ".oDHHMMHHMMDo...............",
    "oDDHMMBGMMMDo...............",
    "oDDDHMMMMMDDo...............",
    ".oDMMMMMMMDo................",
    "..oDHMMBGGMDo...............",
    ".oDDHHMMMDDDo...............",
    "oDDDHHMMMMDDDo..............",
    "oDDHHMMMMMMDDDo.............",
    ".oDDHMMMDDDMMDo.............",
    "..oDGGGGGDDGDo..............",
    "..oKDo....oKDo..............",
    ".oKDo......oKDo.............",
    ".ooo........ooo.............",
];

const MAGE_RUN_B: &[&str] = &[
    "....oo......................",
    "...oMo......................",
    "..oMMooo....................",
    "..oDoHMo....................",
    "...ooRHMMo..................",
    ".....oRHHMo.................",
    "......oRHMMo................",
    ".....oRHHMMDo...............",
    "....oRHHMMMDDo..............",
    "...oRHHMMMMDDo..............",
    "...oBBBBGGBBBo..............",
    "..oRHHHMMMDDo...............",
    ".oRHHHHHHHHMMMo.............",
    "..ooodFFFFFdooo.............",
    ".....oFFEFFEo...............",
    ".....oFFFFFDo...............",
    "....oRHHHHHMo...............",
    "...oRHHMMMHHDo..............",
    "..oDHHMMBGMMMo..............",
    "..oDMHMMMMMMDo..............",
    "...oDMMMMMMMDo..............",
    "...oDHMMBGGMDo..............",
    "...oDDHMMMMDDo..............",
    "...oDDHHMMMDDDo.............",
    "...oDHHMMMMDDDo.............",
    "...oDHHMMMDDDo..............",
    "...oDGGGGGGDDo..............",
    "....oKDo.oKDo...............",
    "....oKDo.oKDo...............",
    "....ooo...ooo...............",
];

const MAGE_AIR: &[&str] = &[
    "..oo........................",
    ".oMo........................",
    "oMMooo......................",
    "oDoHMo......................",
    ".ooRHMMo....................",
    "...oRHHMo...................",
    "....oRHMMo..................",
    "...oRHHMMDo.................",
    "..oRHHMMMDDo................",
    "..oRHHMMMMDDo...............",
    "..oBBBBGGBBBo...............",
    ".oRHHHMMMDDo................",
    "oRHHHHHHHHMMMo..............",
    ".ooodFFFFFdooo..............",
    "....oFFEFFEo................",
    "....oFFFFFDo................",
    "..oRHHHHHHMo................",
    ".oDHHMMHHMMDo...............",
    "oDDHMMBGMMMDo...............",
    "oDDDHMMMMMDDo...............",
    ".oDDMMMMMMMDo...............",
    ".oDDHMMBGGMDo...............",
    "oDDDHHMMMDDDo...............",
    "oDDHHMMMMDDDo...............",
    "oDHHMMMDMMMDDo..............",
    ".oDHHMDDoDGGDo..............",
    "..oGGDo..oSDo...............",
    "...oDo...oKDo...............",
    "..oKDo...ooo................",
    "..ooo.......................",
];

/// Draw the Amber Mage with moody rim lighting, flowing cloak trail, dynamic angled staff,
/// and physical weapon swing arc during slashes!
#[allow(clippy::too_many_arguments)]
pub fn draw_amber_mage(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    on_ground: bool,
    running: bool,
    dashing: bool,
    casting: bool,
    hurt_flash: bool,
    charge_level: u8,
    slash: Option<(SlashDir, f32)>,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let breath = if !running && on_ground && (tick / 22) % 2 == 1 { 1 } else { 0 };
    let bob = if running && on_ground { ((tick / 6) % 2) as i32 } else { breath };

    // Soft elliptical ground contact shadow
    if on_ground {
        fill_ellipse_alpha(fb, cx, by - 1, 10, 3, 0x06030A, 130);
    }

    // Trailing moody cape ribbon (dynamic cloth behind wizard!)
    let flow = if dashing { 12 } else if running { 8 } else if !on_ground { 7 } else { 3 };
    let flutter = ((tick as f32 * 0.22).sin() * 2.0) as i32;
    let cape_y = by - 16 + bob;
    for i in 0..flow {
        let px = cx - dir * (5 + i);
        let sag = (i * i) / 28 + if !on_ground { i / 4 } else { 0 };
        let py = cape_y + sag + (flutter * i) / flow.max(1);
        let col = if i < 2 { ROBE_MID } else if i < flow / 2 { ROBE_DEEP } else { ROBE_DARK };
        fill_rect(fb, px, py - 1, 2, 5 - (i / 4).min(3), INK);
        put_px(fb, px, py, col);
        put_px(fb, px, py + 1, col);
    }

    // Sunfire Charge soft radial aura
    if charge_level > 0 {
        let pulse = 0.8 + ((tick as f32 * 0.35).sin() * 0.2);
        let (acol, rad) = if charge_level >= 2 {
            (0xFF9F43, (22.0 * pulse) as i32)
        } else {
            (0xFFD23F, (16.0 * pulse) as i32)
        };
        radial_glow(fb, cx, by - 14, rad, acol, if charge_level >= 2 { 92 } else { 58 });
        if charge_level >= 2 && (tick / 3) % 2 == 0 {
            draw_ring(fb, cx, by - 14, 15 + ((tick / 2) % 4) as i32, 1, 0xFFF7B8, 130);
        }
    }

    // Choose animation frame
    let sprite = if !on_ground || dashing {
        MAGE_AIR
    } else if running {
        if (tick / 6) % 2 == 0 { MAGE_RUN_A } else { MAGE_RUN_B }
    } else {
        MAGE_IDLE
    };

    let eye_col = if charge_level >= 2 {
        0xFFF7B8
    } else if casting || slash.is_some() {
        0xFFFFFF
    } else {
        0x7CF3FF
    };

    // Draw sprite with selective chromatic ink & rich orange ramp
    draw_sprite(fb, cx, by + bob, !facing_right, sprite, |ch| {
        if hurt_flash {
            return match ch {
                'o' => Some(0x6E1B24),
                'E' => Some(0xFFFFFF),
                _ => Some(if (tick / 2) % 2 == 0 { 0xFFFFFF } else { 0xFF9E9E }),
            };
        }
        match ch {
            'o' => Some(INK),
            'R' => Some(ROBE_RIM),
            'H' => Some(ROBE_HI),
            'M' => Some(ROBE_MID),
            'D' => Some(ROBE_DEEP),
            'S' => Some(ROBE_DARK),
            'B' => Some(HAT_BAND),
            'G' => Some(GOLD),
            'F' => Some(FACE_VOID),
            'd' => Some(0x281736),
            'E' => Some(eye_col),
            'K' => Some(BOOT),
            _ => None,
        }
    });

    // Subtle soft warm light emitted from the mage's presence (grounds figure in dark rooms!)
    radial_glow(fb, cx + dir * 2, by - 16 + bob, 20, 0xFFB042, 24);

    // --- Dynamic curved wooden staff + levitating glowing mana crystal! ---
    // Computes actual shaft angle: idle upright, slight lean forward when casting,
    // sweeping cleanly along the arc during Staff Slash!
    let (hand_x, hand_y, tip_ang) = if let Some((sdir, prog)) = slash {
        let base = match sdir {
            SlashDir::Right => 0.0f32,
            SlashDir::Left => std::f32::consts::PI,
            SlashDir::Up => -std::f32::consts::FRAC_PI_2,
            SlashDir::Down => std::f32::consts::FRAC_PI_2,
        };
        let swing = (prog - 0.5) * 2.15;
        let a = match sdir {
            SlashDir::Left => base - swing,
            _ => base + swing,
        };
        (cx + dir * 5, by - 12 + bob, a)
    } else if casting {
        (cx + dir * 6, by - 13 + bob, if facing_right { -0.18 } else { std::f32::consts::PI + 0.18 })
    } else if dashing {
        (cx - dir * 2, by - 13 + bob, if facing_right { 2.5 } else { 0.65 })
    } else {
        let sway = (tick as f32 * 0.08).sin() * 0.05;
        (cx + dir * 8, by - 11 + bob, -std::f32::consts::FRAC_PI_2 + dir as f32 * 0.22 + sway)
    };

    let back_len = if slash.is_some() { 5.0 } else { 9.0 };
    let tip_len = if slash.is_some() { 20.0 } else { 15.0 };
    let bx = hand_x - (tip_ang.cos() * back_len) as i32;
    let by_s = hand_y - (tip_ang.sin() * back_len) as i32;
    let tx = hand_x + (tip_ang.cos() * tip_len) as i32;
    let ty = hand_y + (tip_ang.sin() * tip_len) as i32;

    // Staff ink outline + warm wooden shaft + highlight
    draw_line(fb, bx, by_s, tx, ty, 2, INK);
    draw_line(fb, bx, by_s, tx, ty, 1, WOOD);
    put_px(fb, (hand_x + tx) / 2, (hand_y + ty) / 2 - 1, WOOD_HI);
    // Brass finial cradle
    fill_circle(fb, tx, ty, 2, GOLD);
    put_px(fb, tx, ty, INK);

    // Levitating glowing mana crystal hovering just past the staff tip!
    let hover = ((tick as f32 * 0.14).sin() * 1.5) as i32;
    let ox = tx + (tip_ang.cos() * 4.0) as i32;
    let oy = ty + (tip_ang.sin() * 4.0) as i32 + if slash.is_some() { 0 } else { hover - 1 };
    let orb_core = if charge_level >= 2 { 0xFFF7B8 } else if casting || slash.is_some() { 0xFFFFFF } else { 0xA8F8FF };
    let orb_glow = if charge_level >= 2 { 0xFF9F43 } else if charge_level == 1 { 0xFFD23F } else { 0x4CE3FF };
    let glow_r = if charge_level >= 2 { 16 } else if casting || slash.is_some() { 13 } else { 10 };
    radial_glow(fb, ox, oy, glow_r, orb_glow, if charge_level >= 2 || casting { 115 } else { 78 });
    fill_circle(fb, ox, oy, 2, orb_glow);
    put_px(fb, ox, oy, orb_core);
    put_px(fb, ox - 1, oy - 1, 0xFFFFFF);
}

// Travelling Merchant pilgrim with wide pointed hood, scarf, clasp & folded robes (24×31)
const MERCHANT_SPRITE: &[&str] = &[
    "......oooo..............",
    ".....oLLPPo.............",
    "....oLLPPPDoo...........",
    "...oLLPPPPPPDo..........",
    "..oLLPPPPPPPDDoo........",
    ".oLPPPGGGGPPPPDDo.......",
    "ooLLPPPPPPPPPPDDo.......",
    ".ooPPFFFFFFFPPoo........",
    "...oPFFGFFGFFo..........",
    "...oPFFFFFFFFo..........",
    "..ooSRRRRRRRSDo.........",
    ".oSSRRRRRRRRRSSDo.......",
    ".oSPPPPGMGPPPPSSo.......",
    "oPPPLPPPGPPPPPDDDo......",
    "oPPPLPPPPPPPPPDDDo......",
    "oPPLPPBGGGBPPPDDDDo.....",
    "oPPLPBBPPPBBPPDDDDo.....",
    "oPPLPPPPPPPPPPDDDDo.....",
    "oDPLPPPPPPPPPPDDDDo.....",
    "oDDPPPPPPPPPPPDDDDo.....",
    "oDDPPPPPPMPPPPDDDDo.....",
    "oDDPPPPPPMPPPPDDDDo.....",
    "oDDPPPPPPPPPPPDDDDo.....",
    ".oDDPPPPPPPPPPDDDo......",
    ".oDDGGGGGGGGGGDDDo......",
    "..oDDPPDDDDPPDDDo.......",
    "..oDDDo....oDDDDo.......",
    "..oKKKo....oKKKKo.......",
    "..oooo......oooo........",
];

/// Draw the hooded Merchant pilgrim beside a warm lantern-lit stall awning & flask shelf!
pub fn draw_merchant(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    let bob = ((tick / 28) % 2) as i32;
    let sway = ((tick as f32 * 0.06).sin() * 2.0) as i32;

    // Rich crimson stall canopy pole & hanging warm brass lantern
    let pole_x = cx - 22;
    fill_rect(fb, pole_x, by - 54, 3, 54, INK);
    fill_rect(fb, pole_x + 1, by - 53, 1, 52, WOOD_HI);
    fill_rect(fb, pole_x, by - 54, 120, 3, INK);
    fill_rect(fb, pole_x + 1, by - 53, 118, 2, WOOD_HI);

    // Scalloped crimson/gold awning cloth
    for i in 0..12 {
        let ax = pole_x + 2 + i * 10;
        let col = if i % 2 == 0 { 0x7A2136 } else { 0x5A1629 };
        fill_rect(fb, ax, by - 51, 10, 7, col);
        fill_rect(fb, ax + 1, by - 44, 8, 2, col);
        put_px(fb, ax + 4, by - 43, GOLD);
    }

    // Swinging brass lantern casting rich golden radial glow!
    let lx = pole_x + 114 + sway;
    let ly = by - 36;
    draw_line(fb, pole_x + 114, by - 51, lx, ly - 3, 1, 0x8F704A);
    radial_glow(fb, lx, ly, 44, 0xFFB042, 72);
    fill_rect(fb, lx - 3, ly - 4, 6, 8, INK);
    fill_rect(fb, lx - 2, ly - 2, 4, 5, 0xFFE27A);
    put_px(fb, lx - 1, ly - 1, 0xFFFFFF);

    // Warm rug under merchant & wares
    fill_rect(fb, cx - 18, by - 3, 116, 4, 0x6E1B33);
    fill_rect(fb, cx - 16, by - 2, 112, 2, 0x9C2847);
    fill_rect(fb, cx - 14, by - 2, 108, 1, GOLD);

    // Lantern ambient pool behind merchant
    radial_glow(fb, cx, by - 22, 34, 0xFFB042, 46);
    fill_ellipse_alpha(fb, cx, by - 1, 12, 3, 0x06030A, 130);

    // Merchant hooded silhouette
    draw_sprite(fb, cx, by - 2 + bob, false, MERCHANT_SPRITE, |ch| match ch {
        'o' => Some(INK),
        'L' => Some(0x9A6AD4),
        'P' => Some(0x5B3280),
        'D' => Some(0x361B52),
        'M' => Some(0x78449E),
        'S' => Some(0xA83232),
        'R' => Some(0xE86342),
        'B' => Some(0x472826),
        'G' => Some(GOLD),
        'F' => Some(FACE_VOID),
        'K' => Some(0x2B1920),
        _ => None,
    });
}

// Rounded armored HardHat (18×16)
const HARDHAT_OPEN: &[&str] = &[
    "......oooooo......",
    "....ooHHHHHHoo....",
    "..ooHHRRHHHHMMoo..",
    ".oHHHHRRHHHHMMMDo.",
    ".oHHMMHHHHMMMMDDo.",
    "oMMMMMMMMMMMMMDDDo",
    "oDDDDDDDDDDDDDDDDo",
    ".oooooooooooooooo.",
    "...oFFFEEFFEFo....",
    "...oFFFFFFFFFo....",
    "...oDMMMMMMMDo....",
    "....ooDDDDDoo.....",
    "...oKDo...oKDo....",
    "..oKKDo...oKKDo...",
    "..oooo.....oooo...",
];

const HARDHAT_SHUT: &[&str] = &[
    "......oooooo......",
    "....ooHHHHHHoo....",
    "..ooHHRRHHHHMMoo..",
    ".oHHHHRRHHHHMMMDo.",
    ".oHHMMHHHHMMMMDDo.",
    "oMMMMMMMMMMMMMDDDo",
    "oDMMMMMMMMMMMMDDDo",
    "oDDDDDDDDDDDDDDDDo",
    ".oDGGGGGGGGGGGGDo.",
    "..oooooooooooooo..",
];

pub fn draw_hardhat(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    shielded: bool,
    chilled: bool,
    telegraph: bool,
    tick: u32,
) {
    fill_ellipse_alpha(fb, cx, by - 1, 9, 2, 0x06030A, 120);
    let bob = if !shielded && (tick / 8) % 2 == 0 { 1 } else { 0 };
    if telegraph {
        radial_glow(fb, cx, by - 10, 18, 0xFF9F43, 68);
    }
    let sprite = if shielded { HARDHAT_SHUT } else { HARDHAT_OPEN };
    draw_sprite(fb, cx, by - bob, false, sprite, |ch| match ch {
        'o' => Some(INK),
        'R' => Some(if chilled { 0xE6FBFF } else { 0xFFF7C4 }),
        'H' => Some(if chilled { 0x8DE8FF } else if telegraph { 0xFFE27A } else { 0xF2BA36 }),
        'M' => Some(if chilled { 0x3596CF } else if telegraph { 0xE86318 } else { 0xB8731E }),
        'D' => Some(if chilled { 0x1D557A } else { 0x6E3818 }),
        'G' => Some(0xD4B06A),
        'F' => Some(FACE_VOID),
        'E' => Some(if telegraph { 0xFF5A5A } else { 0xFFFFFF }),
        'K' => Some(0x331B1C),
        _ => None,
    });
    if telegraph {
        fill_rect(fb, cx - 1, by - 25, 3, 5, 0xFFF7B8);
        put_px(fb, cx, by - 18, 0xFF5A5A);
    }
}

// Winged stone Gargoyle perched/aiming (22×24)
const GARGOYLE_SPRITE: &[&str] = &[
    ".oo................oo.",
    "oHMo..oo......oo..oMMo",
    "oMMo.oHMo....oMMo.oDDo",
    "oMDooHMMooooooMMDooDDo",
    ".oMoHHMMHHHHMMMMDoMo..",
    ".oMoHMMMMMMMMMMMDoMo..",
    "..ooHMMFFFFFFMMMDoMo..",
    "..oHMMMFFEEEFFMMDoMo..",
    "..oMMMMFFFFFFMMMDoMo..",
    "..oDDMMMMMMMMMMDDDo...",
    "...oDDHMMMMMMHDDDo....",
    "...oDDMMMMMMMMDDDo....",
    "...oDDDDMGGMDDDDDo....",
    "....oDDMMMMMMDDDo.....",
    "....oDDDDDDDDDDDo.....",
    "...oDDDo.oo.oDDDo.....",
    "...oMDo..oo..oDDo.....",
    "..oMMDo......oDMDo....",
    "..oDDo........oDDo....",
    "..ooo..........ooo....",
];

pub fn draw_gargoyle(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    chilled: bool,
    telegraph: bool,
) {
    fill_ellipse_alpha(fb, cx, by - 1, 9, 2, 0x06030A, 120);
    if telegraph {
        radial_glow(fb, cx + if facing_right { 3 } else { -3 }, by - 13, 18, 0xFF5A5A, 78);
    }
    draw_sprite(fb, cx, by, !facing_right, GARGOYLE_SPRITE, |ch| match ch {
        'o' => Some(INK),
        'H' => Some(if chilled { 0xB8F0FF } else { 0x9C94BA }),
        'M' => Some(if chilled { 0x4E9BC2 } else { 0x675E82 }),
        'D' => Some(if chilled { 0x265675 } else { 0x3D3554 }),
        'G' => Some(0xD4A85A),
        'F' => Some(FACE_VOID),
        'E' => Some(if telegraph { 0xFFFFFF } else { 0xFF5A5A }),
        _ => None,
    });
}

/// Soft luminous floating Wisp with flickering tail & glowing halo!
pub fn draw_wisp(fb: &mut [u32], cx: i32, cy: i32, chilled: bool, tick: u32) {
    let bob = ((tick as f32 * 0.14).sin() * 3.0) as i32;
    let y = cy + bob;
    let outer = if chilled { 0x42C8FF } else { 0xC158FF };
    let core = if chilled { 0xD8F8FF } else { 0xFFE0FF };
    radial_glow(fb, cx, y, 22, outer, 74);
    // Wispy flame tail curls
    let sway = ((tick as f32 * 0.25).sin() * 2.0) as i32;
    fill_circle(fb, cx - sway, y + 6, 4, outer);
    fill_circle(fb, cx + sway / 2, y + 10, 2, 0x7A2B9E);
    // Rounded spirit head
    fill_circle(fb, cx, y, 7, INK);
    fill_circle(fb, cx, y, 6, outer);
    fill_circle(fb, cx - 1, y - 1, 4, core);
    // Haunting dark eyes
    fill_rect(fb, cx - 3, y - 1, 2, 3, 0x1A0B24);
    fill_rect(fb, cx + 1, y - 1, 2, 3, 0x1A0B24);
}

/// Translucent gelatinous HopSlime with squash-and-stretch, specular highlight & inner core!
pub fn draw_slime(fb: &mut [u32], cx: i32, by: i32, vy: f32, chilled: bool, windup: bool) {
    let (rx, ry) = if windup {
        (11, 6)
    } else if vy < -0.5 {
        (8, 10)
    } else if vy > 0.5 {
        (10, 7)
    } else {
        (9, 8)
    };
    let cy = by - ry;
    fill_ellipse_alpha(fb, cx, by - 1, rx + 1, 2, 0x06030A, 120);
    let body = if chilled { 0x38B0E3 } else if windup { 0x8EF75C } else { 0x2FBF6B };
    let hi = if chilled { 0xB8F8FF } else { 0xD8FFE0 };
    let deep = if chilled { 0x1D5E80 } else { 0x186E42 };
    radial_glow(fb, cx, cy, 16, body, 36);
    fill_ellipse_alpha(fb, cx, cy, rx + 1, ry + 1, INK, 256);
    fill_ellipse_alpha(fb, cx, cy, rx, ry, deep, 240);
    fill_ellipse_alpha(fb, cx, cy - 1, rx - 1, (ry - 1).max(2), body, 225);
    // Glossy droplet highlight
    fill_ellipse_alpha(fb, cx - rx / 3, cy - ry / 2, (rx / 3).max(2), 2, hi, 235);
    // Cute ominous eyes
    fill_rect(fb, cx - 4, cy, 2, 3, INK);
    fill_rect(fb, cx + 2, cy, 2, 3, INK);
    put_px(fb, cx - 4, cy, 0xFFFFFF);
    put_px(fb, cx + 2, cy, 0xFFFFFF);
}

// Boss 1: Towering Horned Cathedral Knight — Iron Sentinel (38×34 connected horns & silhouette!)
const IRON_SENTINEL_SPRITE: &[&str] = &[
    "...oo......................oo.........",
    "..oGGo....................oGGo........",
    "..oRGGoo...oooooooooo...ooGGMo........",
    "...oGGMMoooMMGGGGGGMMoooMMGGoo........",
    "....oRGGMoMMHHHHHHHHMMoMGGMo..........",
    ".....oMMMMMHMMMMMMMMHMMMoMo...........",
    "......oMMMFFEEEEEEEEFFMMMo............",
    ".......oMMFEEWWWWWWEEFMMo.............",
    ".......oMMFFFFFFFFFFFFMMo.............",
    "....oooooooDMMGGGGMMBooooooo..........",
    "..ooHHRRHHooDDDDGGDDDooHHRRHHoo.......",
    ".oHHHMMMMHHoMMMMMMMMMoHHMMMMHHHo......",
    "oHHMMGGGGMMoMMHHHHHHMoMMGGGGMMHHo.....",
    "oHMMMMMMMMMoMMHGGGGHMoMMMMMMMMMHo.....",
    "oDDMMMMMMMDoMMHMMMMHMoDMMMMMMMDDo.....",
    ".oDDGGGGDDDoMMDDDDDDMoDDDGGGGDDo......",
    ".oDDMHHMDDDoDDMGGGGMDoDDDMHHMDDo......",
    ".oDDMMMMDDDoDDDDGGDDDoDDDMMMMDDo......",
    ".oDDMHHMDDDoDDMMMMMMDoDDMHHMDDo.......",
    ".oDMMMMMMDo.oDMMMMMMDo.oDMMMMMMDo.....",
    ".oDDDDDDDDo.oDDGGGGDDo.oDDDDDDDDo.....",
    "..ooDDDooo..oDDDDDDDDo..oooDDDoo......",
    "...oDDDo....oDMMooMMDo....oDDDo.......",
    "....ooo....oDMMDo.oDMMo....ooo........",
    "...........oDMMDo.oDMMo...............",
    "...........oDDDDo.oDDDo...............",
    "..........oDDGGDo.oDGGDo..............",
    "..........oDDDDDo.oDDDDo..............",
    ".........oDDMMMDooDMMMDDDo............",
    ".........oDDDDDDo.oDDDDDDo............",
    ".........oooooooo.oooooooo............",
];

/// Towering Iron Sentinel with connected curved horns, draped crimson cloak, halberd & telegraph!
pub fn draw_iron_sentinel(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    chilled: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let squash = if telegraph { 4 } else { ((tick / 18) % 2) as i32 };
    fill_ellipse_alpha(fb, cx, by - 1, 22, 4, 0x06030A, 160);

    if telegraph {
        radial_glow(fb, cx, by - 22 + squash, 38, 0xFF7B29, 76);
        fill_rect(fb, cx - 2, by - 50 + squash, 4, 8, 0xFFF7B8);
        fill_rect(fb, cx - 1, by - 40 + squash, 2, 2, 0xFF4757);
    } else {
        radial_glow(fb, cx, by - 22, 28, 0x8C2636, 36);
    }

    // Draped trapezoid crimson cape flowing behind shoulders (NO round mouse ears!)
    let sway = ((tick as f32 * 0.12).sin() * 2.5) as i32;
    for row in 0..22i32 {
        let half = 11 + row / 3;
        let py = by - 26 + row + squash;
        let sx = (sway * row) / 22;
        fill_rect(fb, cx - half + sx, py, half * 2, 1, if row > 17 { 0x3A0E1B } else { 0x571426 });
    }

    // Tall Cathedral Halberd silhouette held at right flank!
    let hx = cx + 22;
    let tilt = if telegraph { -5 } else { 0 };
    draw_line(fb, hx - 2, by - 2, hx + tilt, by - 46 + squash, 2, INK);
    draw_line(fb, hx - 2, by - 2, hx + tilt, by - 46 + squash, 1, 0x8F85A6);
    fill_rect(fb, hx + tilt - 1, by - 44 + squash, 7, 10, INK);
    fill_rect(fb, hx + tilt, by - 42 + squash, 5, 7, if chilled { 0x88E2FF } else { 0xB8C6DB });
    put_px(fb, hx + tilt + 4, by - 40 + squash, 0xFFFFFF);

    let visor_col = if telegraph { 0xFF5A36 } else if (tick / 8) % 2 == 0 { 0x7CF3FF } else { 0xFFE27A };
    draw_sprite(fb, cx, by + squash, false, IRON_SENTINEL_SPRITE, |ch| {
        if hurt {
            return match ch {
                'o' => Some(0x6E1B24),
                _ => Some(0xFFFFFF),
            };
        }
        match ch {
            'o' => Some(INK),
            'R' => Some(if chilled { 0xE6FBFF } else { 0xFFE0B8 }),
            'H' => Some(if chilled { 0x88E2FF } else if telegraph { 0xD97036 } else { 0xB85864 }),
            'M' => Some(if chilled { 0x3D8EB8 } else if telegraph { 0xA84122 } else { 0x733240 }),
            'D' | 'B' => Some(if chilled { 0x204B66 } else { 0x3D1C2B }),
            'G' => Some(if telegraph { 0xFFF2A6 } else { 0xE6A840 }),
            'F' => Some(FACE_VOID),
            'E' => Some(visor_col),
            'W' => Some(0xFFFFFF),
            _ => None,
        }
    });
}

/// Boss 2 & 4 floating spectral Archon with curved ember wings, crown & radial aura!
pub fn draw_pyro_archon(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    chilled: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let bob = ((tick as f32 * 0.1).sin() * 4.0) as i32;
    let y = cy + bob;
    let wing_flap = ((tick as f32 * 0.2).sin() * 4.0) as i32;
    let robe_hi = if hurt { 0xFFFFFF } else if chilled { 0x7CE6FF } else if telegraph { 0xFF9F43 } else { 0xA83260 };
    let robe_mid = if hurt { 0xFFFFFF } else if chilled { 0x3582B5 } else { 0x5E1639 };
    let rim = if hurt || telegraph { 0xFFF7B8 } else { GOLD };

    radial_glow(fb, cx, y, if telegraph { 44 } else { 34 }, if chilled { 0x5CEBFF } else { 0xFF6B2B }, if telegraph { 105 } else { 58 });

    // Sweeping feathered flame wings (built from curved lines & ellipses!)
    for side in [-1i32, 1i32] {
        for f in 0..4i32 {
            let fx = cx + side * (16 + f * 6);
            let fy = y - 10 + f * 4 + wing_flap * (f + 1) / 4;
            fill_ellipse_alpha(fb, fx, fy, 6, 3 + (3 - f), if f % 2 == 0 { 0xFF7B29 } else { 0xFFD23F }, 220);
            draw_line(fb, cx + side * 12, y - 4, fx, fy, 1, 0xFFF2A6);
        }
    }

    // Tattered hovering robe body
    fill_ellipse_alpha(fb, cx, y + 2, 15, 20, INK, 256);
    fill_ellipse_alpha(fb, cx, y, 13, 18, robe_mid, 256);
    fill_ellipse_alpha(fb, cx - 2, y - 2, 8, 14, robe_hi, 240);
    // Gold rune hem + drifting wisps at bottom
    for k in -2..=2i32 {
        let wy = y + 18 + (((tick / 6) as i32 + k).abs() % 4);
        fill_circle(fb, cx + k * 5, wy, 2, robe_mid);
    }

    // Radiant spiked crown
    fill_rect(fb, cx - 10, y - 24, 20, 7, INK);
    fill_rect(fb, cx - 8, y - 22, 16, 4, rim);
    draw_line(fb, cx - 8, y - 22, cx - 10, y - 29, 2, rim);
    draw_line(fb, cx, y - 22, cx, y - 31, 2, 0xFFF7B8);
    draw_line(fb, cx + 8, y - 22, cx + 10, y - 29, 2, rim);

    // Hooded shadow face & glowing eyes
    fill_ellipse_alpha(fb, cx, y - 7, 9, 7, FACE_VOID, 256);
    let ec = if telegraph { 0xFFFFFF } else { 0xFFE27A };
    fill_circle(fb, cx - 4, y - 7, 2, ec);
    fill_circle(fb, cx + 4, y - 7, 2, ec);
}

/// Final Boss: Radiant Obsidian-and-Gold Solar Sovereign with spinning eclipse corona!
pub fn draw_solar_sovereign(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    chilled: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let bob = ((tick as f32 * 0.08).sin() * 4.0) as i32;
    let y = cy + bob;
    let core_c = if hurt { 0xFFFFFF } else if chilled { 0x4EC8F0 } else { 0x1E1530 };
    let gold_c = if hurt || telegraph { 0xFFF7B8 } else { 0xFFD23F };

    // Grand solar eclipse aura & spinning golden halo ring!
    radial_glow(fb, cx, y, 56, if telegraph { 0xFF9F43 } else { 0xFFD23F }, if telegraph { 112 } else { 64 });
    draw_ring(fb, cx, y, 30, 2, gold_c, 210);
    draw_ring(fb, cx, y, 34, 1, 0xFFF7B8, 120);
    for k in 0..8 {
        let ang = tick as f32 * 0.032 + (k as f32 / 8.0) * std::f32::consts::TAU;
        let rx = cx + (ang.cos() * 34.0) as i32;
        let ry = y + (ang.sin() * 34.0) as i32;
        let tx = cx + (ang.cos() * 42.0) as i32;
        let ty = y + (ang.sin() * 42.0) as i32;
        draw_line(fb, rx, ry, tx, ty, if k % 2 == 0 { 2 } else { 1 }, if k % 2 == 0 { 0xFFF7B8 } else { 0xFF9F43 });
    }

    // Armored curved mantle & obsidian torso
    fill_ellipse_alpha(fb, cx, y + 4, 21, 22, INK, 256);
    fill_ellipse_alpha(fb, cx, y + 2, 18, 19, core_c, 256);
    draw_ring(fb, cx, y + 2, 15, 2, gold_c, 190);
    // Floating grand crown arcs
    draw_line(fb, cx - 12, y - 16, cx - 16, y - 28, 2, gold_c);
    draw_line(fb, cx - 6, y - 19, cx - 6, y - 31, 2, gold_c);
    draw_line(fb, cx, y - 21, cx, y - 35, 2, 0xFFF7B8);
    draw_line(fb, cx + 6, y - 19, cx + 6, y - 31, 2, gold_c);
    draw_line(fb, cx + 12, y - 16, cx + 16, y - 28, 2, gold_c);

    // Blazing single solar eye slit
    fill_ellipse_alpha(fb, cx, y - 4, 11, 5, INK, 256);
    fill_ellipse_alpha(fb, cx, y - 4, 8, 3, if telegraph { 0xFFFFFF } else { 0xFFB042 }, 256);
    fill_circle(fb, cx, y - 4, 2, 0xFFFFFF);
    put_px_add(fb, cx - 9, y - 4, 0xFFF7B8, 180);
    put_px_add(fb, cx + 9, y - 4, 0xFFF7B8, 180);
}

pub fn draw_heart_potion_icon(fb: &mut [u32], x: i32, y: i32) {
    fill_circle(fb, x + 5, y + 6, 4, INK);
    fill_circle(fb, x + 5, y + 6, 3, 0xFF477E);
    fill_rect(fb, x + 3, y + 1, 4, 2, 0xD4B07A);
    put_px(fb, x + 4, y + 4, 0xFFD2E2);
}

pub fn draw_soul_orb_icon(fb: &mut [u32], x: i32, y: i32) {
    radial_glow(fb, x + 5, y + 5, 9, 0x38D1FF, 80);
    fill_circle(fb, x + 5, y + 5, 4, INK);
    fill_circle(fb, x + 5, y + 5, 3, 0x2CB6F2);
    put_px(fb, x + 4, y + 4, 0xFFFFFF);
}

pub fn draw_nova_flask_icon(fb: &mut [u32], x: i32, y: i32) {
    radial_glow(fb, x + 5, y + 5, 9, 0xFFD23F, 75);
    fill_circle(fb, x + 5, y + 6, 4, INK);
    fill_circle(fb, x + 5, y + 6, 3, 0xFFB042);
    fill_rect(fb, x + 3, y + 1, 4, 2, 0xFFF7B8);
    put_px(fb, x + 4, y + 4, 0xFFF7B8);
}

/// Rounded terracotta amphora urn with soft highlight & rim.
pub fn draw_urn(fb: &mut [u32], cx: i32, by: i32) {
    fill_ellipse_alpha(fb, cx, by - 1, 8, 2, 0x06030A, 110);
    fill_ellipse_alpha(fb, cx, by - 7, 8, 7, INK, 256);
    fill_ellipse_alpha(fb, cx, by - 7, 6, 5, 0x8C4A34, 256);
    fill_ellipse_alpha(fb, cx - 2, by - 8, 3, 4, 0xC97A50, 230);
    fill_rect(fb, cx - 5, by - 14, 10, 3, INK);
    fill_rect(fb, cx - 4, by - 13, 8, 2, 0xE6A840);
    fill_rect(fb, cx - 5, by - 7, 10, 1, GOLD);
}

/// Ornate Save Shrine statue with floating emerald crystal & radial sanctuary glow!
pub fn draw_save_shrine(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    let bob = ((tick as f32 * 0.08).sin() * 3.0) as i32;
    radial_glow(fb, cx, by - 26 + bob, 44, 0x57E37A, 62);
    fill_ellipse_alpha(fb, cx, by - 1, 16, 3, 0x06030A, 130);
    // Stepped stone pedestal base
    fill_rect(fb, cx - 13, by - 6, 26, 6, INK);
    fill_rect(fb, cx - 12, by - 5, 24, 4, 0x263B3A);
    fill_rect(fb, cx - 10, by - 14, 20, 9, INK);
    fill_rect(fb, cx - 9, by - 13, 18, 7, 0x324F4D);
    fill_rect(fb, cx - 12, by - 15, 24, 2, 0x57E37A);
    // Floating faceted emerald crystal
    let cy = by - 30 + bob;
    draw_line(fb, cx, cy - 10, cx - 6, cy, 2, INK);
    draw_line(fb, cx, cy - 10, cx + 6, cy, 2, INK);
    draw_line(fb, cx, cy + 10, cx - 6, cy, 2, INK);
    draw_line(fb, cx, cy + 10, cx + 6, cy, 2, INK);
    fill_ellipse_alpha(fb, cx, cy, 5, 8, 0x57E37A, 256);
    fill_ellipse_alpha(fb, cx - 1, cy - 2, 3, 5, 0xB8FFCA, 256);
    put_px(fb, cx - 1, cy - 4, 0xFFFFFF);
}

/// Draw crisp Boss skull / Treasure crown emblem near a doorway!
pub fn draw_door_emblem(fb: &mut [u32], ex: i32, ey: i32, dest_kind: RoomKind, glow_c: u32) {
    match dest_kind {
        RoomKind::Boss => {
            radial_glow(fb, ex, ey, 14, 0xFF2E4C, 65);
            fill_circle(fb, ex, ey - 1, 6, INK);
            fill_circle(fb, ex, ey - 1, 5, 0xF5EFE6);
            fill_rect(fb, ex - 3, ey + 3, 6, 3, INK);
            fill_rect(fb, ex - 2, ey + 3, 4, 2, 0xF5EFE6);
            fill_rect(fb, ex - 3, ey - 2, 2, 2, glow_c);
            fill_rect(fb, ex + 1, ey - 2, 2, 2, glow_c);
            put_px(fb, ex, ey + 1, INK);
        }
        RoomKind::Treasure => {
            radial_glow(fb, ex, ey, 13, 0xFFD23F, 58);
            fill_rect(fb, ex - 6, ey - 3, 12, 8, INK);
            fill_rect(fb, ex - 5, ey - 1, 10, 5, 0xFFD23F);
            fill_rect(fb, ex - 5, ey - 3, 2, 2, 0xFFD23F);
            fill_rect(fb, ex - 1, ey - 4, 3, 3, 0xFFF7B8);
            fill_rect(fb, ex + 3, ey - 3, 2, 2, 0xFFD23F);
        }
        _ => {}
    }
}

pub fn draw_pedestal(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    kind: PedestalKind,
    price: u32,
    gold: u32,
    tick: u32,
) {
    fill_ellipse_alpha(fb, cx, by - 1, 12, 2, 0x06030A, 120);
    fill_rect(fb, cx - 10, by - 12, 20, 12, INK);
    fill_rect(fb, cx - 9, by - 11, 18, 10, 0x3D3554);
    fill_rect(fb, cx - 11, by - 13, 22, 3, 0x8F85B0);
    fill_rect(fb, cx - 10, by - 13, 20, 1, 0xD4C8E8);

    let bob = ((tick as f32 * 0.1).sin() * 3.0) as i32;
    let iy = by - 30 + bob;
    let glow = match kind {
        PedestalKind::Relic(it) => it.color(),
        PedestalKind::HeartPotion => 0xFF5A8A,
        PedestalKind::SoulOrb => 0x5CEBFF,
        PedestalKind::NovaFlask => 0xFFD23F,
    };
    radial_glow(fb, cx, iy + 5, 22, glow, 82);
    match kind {
        PedestalKind::Relic(it) => draw_item_icon(fb, cx - 5, iy, it),
        PedestalKind::HeartPotion => draw_heart_potion_icon(fb, cx - 5, iy),
        PedestalKind::SoulOrb => draw_soul_orb_icon(fb, cx - 5, iy),
        PedestalKind::NovaFlask => draw_nova_flask_icon(fb, cx - 5, iy),
    }

    if price > 0 {
        let pcol = if gold >= price { 0xFFD23F } else { 0xFF6B6B };
        let txt = format!("{price}G");
        draw_text_shadow(fb, cx - (txt.len() as i32 * 3), by - 44, &txt, pcol, 1);
    }
}
