//! Iconic pixel-art sprites for Amber Mage: a proper fantasy wizard in flowing
//! orange robes with tall bent pointed hat & levitating crystal staff, clear
//! telegraphed enemies, Merchant NPC, pedestals, and Heart Potion.

use crate::font::{draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect};
use crate::items::draw_item_icon;
use crate::rooms::{PedestalKind, RoomKind};

const OUTLINE: u32 = 0x160C18;
const ROBE_HI: u32 = 0xFFB042;   // bright saffron highlight
const ROBE_MID: u32 = 0xE86318;  // rich tangerine orange cloak/robes
const ROBE_DEEP: u32 = 0x9C2F10; // deep burnt-orange shadow folds
const HAT_BAND: u32 = 0x4E214F;  // deep arcane plum band contrasting orange!
const GOLD: u32 = 0xFFE26A;      // buckle, trim & hem runes
const FACE_SHADOW: u32 = 0x1B0F26;
const STAFF_WOOD: u32 = 0x7A4726;
const STAFF_HI: u32 = 0xBA7844;

/// Draw the iconic hooded wizard centered horizontally at `cx`, boots at `by`.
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
    tick: u32,
) {
    draw_mage_themed(
        fb, cx, by, facing_right, on_ground, running, dashing, casting, hurt_flash, charge_level,
        (ROBE_HI, ROBE_MID, ROBE_DEEP, HAT_BAND, 0x7CF3FF),
        tick,
    );
}

/// Draw a wizard with customizable `(hi, mid, deep, band, eye)` palette for Amber / Frost / Storm!
#[allow(clippy::too_many_arguments)]
pub fn draw_mage_themed(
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
    pal: (u32, u32, u32, u32, u32),
    tick: u32,
) {
    let (p_hi, p_mid, p_deep, p_band, p_eye) = pal;
    let dir = if facing_right { 1 } else { -1 };
    let bob = if running && on_ground { ((tick / 5) % 2) as i32 } else { 0 };
    let y0 = by - 26 + bob;

    // Ground contact shadow
    if on_ground {
        fill_rect_alpha(fb, cx - 9, by - 1, 18, 3, 0x07040C, 120);
    }

    // Charge aura (Sunfire Core!)
    if charge_level > 0 {
        let pulse = (tick / 2) % 2 == 0;
        let aura = if charge_level >= 2 {
            if pulse { 0xFFF7B8 } else { 0xFF7B29 }
        } else if pulse {
            0xFFD23F
        } else {
            p_mid
        };
        stroke_rect(fb, cx - 12, y0 - 2, 24, 29, aura);
    }

    let r_hi = if hurt_flash { 0xFFFFFF } else { p_hi };
    let r_mid = if hurt_flash { 0xFF8C8C } else { p_mid };
    let r_deep = if hurt_flash { 0xBF3232 } else { p_deep };

    // --- 1. Billowing back cloak tail (trails dynamically when moving/dashing!) ---
    let flow = if dashing { 6 } else if running { 4 } else if !on_ground { 3 } else { 1 };
    fill_rect(fb, cx - dir * (6 + flow), y0 + 13, 5 + flow, 9, OUTLINE);
    fill_rect(fb, cx - dir * (5 + flow), y0 + 14, 4 + flow, 7, r_deep);

    // --- 2. Proper flared wizard robe skirt & animated boots ---
    let stride = if running && on_ground && (tick / 5) % 2 == 0 { 2 } else { 0 };
    fill_rect(fb, cx - 6 - stride, by - 3, 4, 3, 0x3A1E15);
    fill_rect(fb, cx + 2 + stride, by - 3, 4, 3, 0x3A1E15);

    // Flared lower robe
    fill_rect(fb, cx - 8, by - 9, 16, 7, OUTLINE);
    fill_rect(fb, cx - 7, by - 10, 14, 7, r_mid);
    fill_rect(fb, cx - 6, by - 10, 4, 7, r_hi);
    // Gold rune hem along bottom edge of robe
    fill_rect(fb, cx - 7, by - 4, 14, 1, GOLD);
    put_px(fb, cx - 4, by - 5, GOLD);
    put_px(fb, cx + 3, by - 5, GOLD);

    // Torso & draped shoulder mantle
    fill_rect(fb, cx - 7, y0 + 10, 14, 9, OUTLINE);
    fill_rect(fb, cx - 6, y0 + 11, 12, 8, r_mid);
    fill_rect(fb, cx - 5, y0 + 11, 5, 7, r_hi);
    // Gold belt sash & buckle
    fill_rect(fb, cx - 6, y0 + 16, 12, 2, p_band);
    fill_rect(fb, cx + dir - 1, y0 + 16, 3, 2, GOLD);
    // Shoulder scarf/mantle flare
    fill_rect(fb, cx - 8, y0 + 10, 16, 3, OUTLINE);
    fill_rect(fb, cx - 7, y0 + 11, 14, 2, r_hi);

    // --- 3. Mysterious shadowed wizard face + bright expressive eyes ---
    let fx = cx + dir;
    fill_rect(fb, fx - 4, y0 + 6, 8, 5, FACE_SHADOW);
    let eye_col = if charge_level >= 2 { 0xFFF7B8 } else if casting { 0xFFFFFF } else { p_eye };
    fill_rect(fb, fx - 2 + dir, y0 + 8, 2, 2, eye_col);
    fill_rect(fb, fx + 1 + dir, y0 + 8, 2, 2, eye_col);

    // --- 4. Classic tall wide-brimmed bent pointed wizard hat! ---
    // Wide curved brim
    fill_rect(fb, cx - 10, y0 + 5, 20, 3, OUTLINE);
    fill_rect(fb, cx - 9, y0 + 6, 18, 2, r_mid);
    fill_rect(fb, cx - 8, y0 + 6, 12, 1, r_hi);
    // Hat band + gold buckle above brim
    fill_rect(fb, cx - 6, y0 + 4, 12, 2, p_band);
    fill_rect(fb, cx + dir * 2 - 1, y0 + 4, 3, 2, GOLD);
    // Tapering cone rising high
    fill_rect(fb, cx - 6, y0 + 1, 12, 3, OUTLINE);
    fill_rect(fb, cx - 5, y0 + 2, 10, 2, r_mid);
    fill_rect(fb, cx - 4, y0 + 2, 5, 2, r_hi);
    fill_rect(fb, cx - 4, y0 - 2, 8, 3, OUTLINE);
    fill_rect(fb, cx - 3, y0 - 1, 6, 2, r_mid);
    fill_rect(fb, cx - 2, y0 - 1, 3, 2, r_hi);
    // Drooping pointed tip bending backward!
    fill_rect(fb, cx - dir * 5 - 1, y0 - 4, 6, 3, OUTLINE);
    fill_rect(fb, cx - dir * 4 - 1, y0 - 3, 4, 2, r_mid);
    fill_rect(fb, cx - dir * 7 - 1, y0 - 2, 3, 3, OUTLINE);
    put_px(fb, cx - dir * 6, y0 - 1, r_deep);

    // --- 5. Curved wooden arcane staff + levitating mana crystal orb! ---
    let reach = if casting { 4 } else { 0 };
    let sx = cx + dir * (8 + reach);
    let sy_bot = by - 2;
    let sy_top = y0 + 4;
    // Vertical wooden staff shaft
    for y in sy_top..sy_bot {
        put_px(fb, sx - 1, y, OUTLINE);
        put_px(fb, sx, y, if (y & 3) == 0 { STAFF_HI } else { STAFF_WOOD });
        put_px(fb, sx + 1, y, OUTLINE);
    }
    // Crooked finial fork holding the orb
    fill_rect(fb, sx - 2, sy_top - 2, 5, 3, OUTLINE);
    put_px(fb, sx - 1, sy_top - 1, GOLD);
    put_px(fb, sx + 1, sy_top - 1, GOLD);

    // Levitating glowing mana crystal!
    let hover = ((tick / 8) % 2) as i32;
    let oy = sy_top - 5 - hover;
    let orb_c = if charge_level >= 2 { 0xFFF7B8 } else if casting { 0xFFFFFF } else { 0x7CF3FF };
    fill_rect(fb, sx - 2, oy - 2, 5, 5, OUTLINE);
    fill_rect(fb, sx - 1, oy - 1, 3, 3, orb_c);
    put_px(fb, sx - 1, oy - 1, 0xFFFFFF);
    if casting || charge_level > 0 {
        put_px(fb, sx - 3, oy, 0xFFF7B8);
        put_px(fb, sx + 3, oy, 0xFFF7B8);
        put_px(fb, sx, oy - 3, 0xFFF7B8);
    }
}

/// Draw the hooded purple-cloak Merchant NPC in the Shop room!
pub fn draw_merchant(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    let bob = ((tick / 20) % 2) as i32;
    let y0 = by - 28 + bob;
    // Lantern light halo behind merchant
    fill_rect_alpha(fb, cx - 22, y0 - 8, 44, 44, 0xFFD23F, 26);
    // Cloak
    fill_rect(fb, cx - 10, y0 + 10, 20, 18, OUTLINE);
    fill_rect(fb, cx - 9, y0 + 11, 18, 16, 0x4E2B6E);
    fill_rect(fb, cx - 8, y0 + 11, 5, 16, 0x7A4EA6);
    fill_rect(fb, cx - 9, by - 4, 18, 2, GOLD);
    // Hood + warm smiling eyes
    fill_rect(fb, cx - 7, y0 + 2, 14, 10, OUTLINE);
    fill_rect(fb, cx - 6, y0 + 3, 12, 8, 0x62378A);
    fill_rect(fb, cx - 4, y0 + 5, 8, 5, FACE_SHADOW);
    fill_rect(fb, cx - 3, y0 + 6, 2, 2, GOLD);
    fill_rect(fb, cx + 1, y0 + 6, 2, 2, GOLD);
    // Wooden stall table
    fill_rect(fb, cx - 26, by - 10, 52, 10, OUTLINE);
    fill_rect(fb, cx - 25, by - 9, 50, 3, 0xB87A42);
    fill_rect(fb, cx - 25, by - 6, 50, 5, 0x6E3E1F);
}

pub fn draw_hardhat(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    shielded: bool,
    chilled: bool,
    telegraph: bool,
    tick: u32,
) {
    let h = if shielded { 12 } else { 17 };
    let y0 = by - h;
    let dome_hi = if chilled { 0x9DEFFF } else if telegraph { 0xFFFFFF } else { 0xFFE55C };
    let dome_mid = if chilled { 0x3DA6E8 } else if telegraph { 0xFF9130 } else { 0xE59B20 };
    let step = if !shielded && (tick / 8) % 2 == 0 { 1 } else { 0 };
    fill_rect(fb, cx - 7, by - 3 + step, 5, 3, 0x382018);
    fill_rect(fb, cx + 2, by - 3 - step, 5, 3, 0x382018);
    fill_rect(fb, cx - 9, y0 + 2, 18, 9, OUTLINE);
    fill_rect(fb, cx - 7, y0, 14, 11, OUTLINE);
    fill_rect(fb, cx - 8, y0 + 3, 16, 7, dome_mid);
    fill_rect(fb, cx - 6, y0 + 1, 12, 4, dome_hi);
    fill_rect(fb, cx - 1, y0 + 2, 2, 5, 0xFFFFFF);
    fill_rect(fb, cx - 3, y0 + 4, 6, 1, 0xFFFFFF);
    if !shielded {
        fill_rect(fb, cx - 5, y0 + 10, 10, 4, 0x201526);
        fill_rect(fb, cx - 3, y0 + 11, 2, 2, 0xFFFFFF);
        fill_rect(fb, cx + 1, y0 + 11, 2, 2, 0xFFFFFF);
    }
    if telegraph {
        fill_rect(fb, cx - 1, y0 - 8, 3, 5, 0xFFF2A6);
        put_px(fb, cx, y0 - 2, 0xFF5A5A);
    }
}

pub fn draw_gargoyle(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    chilled: bool,
    telegraph: bool,
) {
    let dir = if facing_right { 1 } else { -1 };
    let y0 = by - 22;
    let body = if chilled { 0x5BA8C9 } else { 0x7A738E };
    let hi = if chilled { 0xB8F0FF } else { 0xB4ACCF };
    fill_rect(fb, cx - 8, y0 + 4, 16, 18, OUTLINE);
    fill_rect(fb, cx - 7, y0 + 5, 14, 16, body);
    fill_rect(fb, cx - 6, y0 + 5, 12, 4, hi);
    fill_rect(fb, cx - 7, y0, 3, 5, OUTLINE);
    fill_rect(fb, cx + 4, y0, 3, 5, OUTLINE);
    let eye_col = if telegraph { 0xFFFFFF } else { 0xFF5A5A };
    fill_rect(fb, cx + dir * 2 - 1, y0 + 9, 4, 3, eye_col);
    if telegraph {
        stroke_rect(fb, cx + dir * 2 - 3, y0 + 7, 8, 7, 0xFFD23F);
    }
}

pub fn draw_wisp(fb: &mut [u32], cx: i32, cy: i32, chilled: bool, tick: u32) {
    let bob = ((tick as f32 * 0.14).sin() * 3.0) as i32;
    let y = cy + bob;
    let c1 = if chilled { 0x62C8FF } else { 0xC158FF };
    let c2 = if chilled { 0xD8F8FF } else { 0xFFB8FF };
    fill_rect(fb, cx - 7, y - 7, 14, 14, OUTLINE);
    fill_rect(fb, cx - 6, y - 6, 12, 12, c1);
    fill_rect(fb, cx - 4, y - 4, 8, 8, c2);
    fill_rect(fb, cx - 3, y - 2, 2, 3, 0x1A0B24);
    fill_rect(fb, cx + 1, y - 2, 2, 3, 0x1A0B24);
}

pub fn draw_slime(fb: &mut [u32], cx: i32, by: i32, vy: f32, chilled: bool, windup: bool) {
    let (w, h) = if windup {
        (22, 10)
    } else if vy < -0.5 {
        (15, 17)
    } else if vy > 0.5 {
        (19, 13)
    } else {
        (18, 14)
    };
    let y0 = by - h;
    let c1 = if chilled { 0x45B8E8 } else if windup { 0x9DFF70 } else { 0x3FD67A };
    let c2 = if chilled { 0xB8F8FF } else { 0xD8FFE0 };
    fill_rect(fb, cx - w / 2, y0, w, h, OUTLINE);
    fill_rect(fb, cx - w / 2 + 1, y0 + 1, w - 2, h - 2, c1);
    fill_rect(fb, cx - w / 2 + 2, y0 + 2, w - 6, 3, c2);
    fill_rect(fb, cx - 4, y0 + (h / 2) - 1, 2, 3, OUTLINE);
    fill_rect(fb, cx + 2, y0 + (h / 2) - 1, 2, 3, OUTLINE);
}

pub fn draw_iron_sentinel(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    chilled: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let w = 36;
    let h = 42;
    let x0 = cx - w / 2;
    let y0 = by - h;
    let armor = if hurt { 0xFFFFFF } else if chilled { 0x4EAAD4 } else if telegraph { 0xC95A2B } else { 0x8C3D4B };
    let trim = if hurt || telegraph { 0xFFF2A6 } else { 0xE69B3A };
    let hi = if chilled { 0xB8F0FF } else { 0xC96C7A };

    fill_rect(fb, x0 + 2, by - 7, 13, 7, OUTLINE);
    fill_rect(fb, x0 + 21, by - 7, 13, 7, OUTLINE);
    fill_rect(fb, x0 + 3, by - 6, 11, 5, trim);
    fill_rect(fb, x0 + 22, by - 6, 11, 5, trim);
    fill_rect(fb, x0, y0 + 6, w, h - 13, OUTLINE);
    fill_rect(fb, x0 + 2, y0 + 8, w - 4, h - 17, armor);
    fill_rect(fb, x0 + 3, y0 + 9, w - 6, 5, hi);
    fill_rect(fb, x0 + 5, y0, w - 10, 8, OUTLINE);
    fill_rect(fb, x0 + 7, y0 + 2, w - 14, 5, trim);
    let visor = if telegraph || (tick / 6) % 2 == 0 { 0xFFF2A6 } else { 0x7CF3FF };
    fill_rect(fb, x0 + 8, y0 + 15, w - 16, 6, FACE_SHADOW);
    fill_rect(fb, x0 + 10, y0 + 17, w - 20, 3, visor);
    fill_rect(fb, x0 - 4, y0 + 10, 7, 12, OUTLINE);
    fill_rect(fb, x0 + w - 3, y0 + 10, 7, 12, OUTLINE);
    fill_rect(fb, x0 - 3, y0 + 11, 5, 10, trim);
    fill_rect(fb, x0 + w - 2, y0 + 11, 5, 10, trim);
}

pub fn draw_heart_potion_icon(fb: &mut [u32], x: i32, y: i32) {
    fill_rect(fb, x, y, 10, 10, 0x101321);
    stroke_rect(fb, x, y, 10, 10, 0xFF5A8A);
    fill_rect(fb, x + 3, y + 1, 4, 2, 0xD4B07A);
    fill_rect(fb, x + 2, y + 3, 6, 5, 0xFF477E);
    fill_rect(fb, x + 3, y + 4, 2, 2, 0xFFC2D6);
}

pub fn draw_soul_orb_icon(fb: &mut [u32], x: i32, y: i32) {
    fill_rect(fb, x, y, 10, 10, 0x101321);
    stroke_rect(fb, x, y, 10, 10, 0x5CEBFF);
    fill_rect(fb, x + 2, y + 2, 6, 6, 0x2CB6F2);
    fill_rect(fb, x + 3, y + 3, 4, 4, 0xB8F8FF);
    put_px(fb, x + 3, y + 3, 0xFFFFFF);
}

pub fn draw_urn(fb: &mut [u32], cx: i32, by: i32) {
    fill_rect(fb, cx - 7, by - 14, 14, 14, OUTLINE);
    fill_rect(fb, cx - 6, by - 12, 12, 10, 0x8F4D36);
    fill_rect(fb, cx - 5, by - 11, 4, 8, 0xC97A50);
    fill_rect(fb, cx - 5, by - 15, 10, 3, OUTLINE);
    fill_rect(fb, cx - 4, by - 14, 8, 2, 0xE69B3A);
    fill_rect(fb, cx - 6, by - 7, 12, 1, GOLD);
}

/// Floor 2+ floating boss: Pyro Archon!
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
    let robe = if hurt { 0xFFFFFF } else if chilled { 0x3D9ED4 } else if telegraph { 0xFF7B29 } else { 0x6E1B42 };
    let trim = if hurt || telegraph { 0xFFF2A6 } else { GOLD };

    // Floating flame wings
    let flap = ((tick / 6) % 2) as i32 * 3;
    fill_rect(fb, cx - 26, y - 10 + flap, 10, 14, OUTLINE);
    fill_rect(fb, cx - 25, y - 9 + flap, 8, 12, 0xFF6B2B);
    fill_rect(fb, cx + 16, y - 10 + flap, 10, 14, OUTLINE);
    fill_rect(fb, cx + 17, y - 9 + flap, 8, 12, 0xFF6B2B);

    // Tall spectral robe body
    fill_rect(fb, cx - 14, y - 14, 28, 30, OUTLINE);
    fill_rect(fb, cx - 12, y - 12, 24, 26, robe);
    fill_rect(fb, cx - 12, y + 10, 24, 3, trim);

    // Radiant floating crown & glowing eyes
    fill_rect(fb, cx - 10, y - 22, 20, 9, OUTLINE);
    fill_rect(fb, cx - 8, y - 20, 16, 6, trim);
    fill_rect(fb, cx - 9, y - 25, 4, 4, trim);
    fill_rect(fb, cx - 2, y - 26, 4, 5, trim);
    fill_rect(fb, cx + 5, y - 25, 4, 4, trim);

    fill_rect(fb, cx - 8, y - 8, 16, 8, FACE_SHADOW);
    let eye_c = if telegraph { 0xFFFFFF } else { 0xFFE26A };
    fill_rect(fb, cx - 6, y - 5, 4, 3, eye_c);
    fill_rect(fb, cx + 2, y - 5, 4, 3, eye_c);
}

/// True Floor 5 Final Boss: radiant gold-and-obsidian Solar Sovereign!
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
    let core_c = if hurt { 0xFFFFFF } else if chilled { 0x7CF3FF } else if telegraph { 0xFF7B29 } else { 0x241B36 };
    let gold_c = if hurt || telegraph { 0xFFF7B8 } else { 0xFFD23F };

    // Spinning radiant sun-halo behind the Sovereign
    for k in 0..8 {
        let ang = tick as f32 * 0.04 + (k as f32 / 8.0) * std::f32::consts::TAU;
        let rx = cx + (ang.cos() * 28.0) as i32;
        let ry = y + (ang.sin() * 28.0) as i32;
        fill_rect(fb, rx - 3, ry - 3, 6, 6, if k % 2 == 0 { 0xFFF2A6 } else { 0xFF8838 });
    }
    // Armored obsidian chest & cape
    fill_rect(fb, cx - 18, y - 16, 36, 36, OUTLINE);
    fill_rect(fb, cx - 16, y - 14, 32, 32, core_c);
    fill_rect(fb, cx - 16, y + 10, 32, 4, gold_c);
    // Grand solar crown
    fill_rect(fb, cx - 14, y - 24, 28, 10, OUTLINE);
    fill_rect(fb, cx - 12, y - 22, 24, 6, gold_c);
    fill_rect(fb, cx - 12, y - 28, 4, 6, gold_c);
    fill_rect(fb, cx - 2, y - 30, 4, 8, 0xFFF7B8);
    fill_rect(fb, cx + 8, y - 28, 4, 6, gold_c);
    // Glowing blazing eye slit
    fill_rect(fb, cx - 10, y - 6, 20, 6, OUTLINE);
    fill_rect(fb, cx - 8, y - 4, 16, 3, if telegraph { 0xFFFFFF } else { 0xFFB042 });
}

/// Draw unmistakable diegetic *Binding of Isaac*-style room doors!
/// `side`: 0=left, 1=right, 2=up, 3=down.
pub fn draw_special_door(
    fb: &mut [u32],
    side: u8,
    dest_kind: RoomKind,
    open: bool,
    tick: u32,
) {
    let pulse = (tick / 12) % 2 == 0;
    let (frame_c, accent_c, glow_c) = match dest_kind {
        RoomKind::Boss => (0x7A1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
        RoomKind::Treasure => (0x8F6519, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
        RoomKind::Shop => (0x1B6B4A, 0x57E37A, if pulse { 0xB8FFCA } else { 0xFFD23F }),
        _ => (0x4A4169, 0x7CF3FF, if pulse { 0xFFFFFF } else { 0x7CF3FF }),
    };

    // Tiny recognizable emblem drawn near the doorway (skull / crown / coin)
    let draw_emblem = |fb: &mut [u32], ex: i32, ey: i32| match dest_kind {
        RoomKind::Boss => {
            // Bold crimson-bone SKULL warning icon!
            fill_rect(fb, ex - 5, ey - 5, 11, 9, OUTLINE);
            fill_rect(fb, ex - 4, ey - 4, 9, 6, 0xF5EFE6);
            fill_rect(fb, ex - 3, ey + 2, 7, 2, 0xF5EFE6);
            fill_rect(fb, ex - 3, ey - 2, 2, 2, glow_c);
            fill_rect(fb, ex + 2, ey - 2, 2, 2, glow_c);
            put_px(fb, ex, ey, OUTLINE);
            put_px(fb, ex - 1, ey + 3, OUTLINE);
            put_px(fb, ex + 1, ey + 3, OUTLINE);
        }
        RoomKind::Treasure => {
            // Golden CROWN emblem!
            fill_rect(fb, ex - 5, ey - 4, 11, 8, OUTLINE);
            fill_rect(fb, ex - 4, ey - 1, 9, 4, 0xFFD23F);
            fill_rect(fb, ex - 4, ey - 3, 2, 2, 0xFFD23F);
            fill_rect(fb, ex - 1, ey - 3, 3, 2, 0xFFF7B8);
            fill_rect(fb, ex + 3, ey - 3, 2, 2, 0xFFD23F);
        }
        RoomKind::Shop => {
            // Bright coin/lantern Shop emblem!
            fill_rect(fb, ex - 4, ey - 4, 9, 9, OUTLINE);
            fill_rect(fb, ex - 3, ey - 3, 7, 7, 0x57E37A);
            fill_rect(fb, ex - 1, ey - 2, 3, 5, 0xFFF7B8);
        }
        _ => {}
    };

    match side {
        0 => {
            // Left door archway (x=0, y=176..240)
            fill_rect(fb, 0, 170, 12, 74, OUTLINE);
            fill_rect(fb, 0, 172, 10, 70, frame_c);
            if open {
                fill_rect(fb, 0, 178, 8, 58, 0x0A0812);
                fill_rect(fb, 8, 178, 2, 58, accent_c);
                draw_text_shadow(fb, 14, 202, "<", glow_c, 1);
            } else {
                fill_rect(fb, 2, 178, 6, 58, accent_c);
            }
            if !matches!(dest_kind, RoomKind::Start | RoomKind::Combat) {
                draw_emblem(fb, 14, 162);
            }
        }
        1 => {
            // Right door archway (x=468..480, y=176..240)
            fill_rect(fb, 468, 170, 12, 74, OUTLINE);
            fill_rect(fb, 470, 172, 10, 70, frame_c);
            if open {
                fill_rect(fb, 472, 178, 8, 58, 0x0A0812);
                fill_rect(fb, 470, 178, 2, 58, accent_c);
                draw_text_shadow(fb, 458, 202, ">", glow_c, 1);
            } else {
                fill_rect(fb, 472, 178, 6, 58, accent_c);
            }
            if !matches!(dest_kind, RoomKind::Start | RoomKind::Combat) {
                draw_emblem(fb, 464, 162);
            }
        }
        2 => {
            // Top door archway (x=208..272, y=0..32)
            fill_rect(fb, 202, 0, 76, 30, OUTLINE);
            fill_rect(fb, 204, 0, 72, 28, frame_c);
            if open {
                fill_rect(fb, 210, 0, 60, 26, 0x0A0812);
                fill_rect(fb, 204, 26, 72, 2, accent_c);
                draw_text_shadow(fb, 237, 32, "^", glow_c, 1);
            } else {
                fill_rect(fb, 210, 18, 60, 8, accent_c);
            }
            if !matches!(dest_kind, RoomKind::Start | RoomKind::Combat) {
                draw_emblem(fb, 240, 14);
            }
        }
        _ => {
            // Bottom exit grate (x=208..272, y=240..270)
            fill_rect(fb, 202, 238, 76, 32, OUTLINE);
            fill_rect(fb, 204, 240, 72, 30, frame_c);
            if open {
                fill_rect(fb, 210, 240, 60, 6, glow_c);
                fill_rect(fb, 210, 246, 60, 24, 0x0A0812);
                draw_text_shadow(fb, 237, 228, "v", glow_c, 1);
            } else {
                fill_rect(fb, 210, 240, 60, 6, accent_c);
            }
            if !matches!(dest_kind, RoomKind::Start | RoomKind::Combat) {
                draw_emblem(fb, 240, 256);
            }
        }
    }
}

pub fn draw_nova_flask_icon(fb: &mut [u32], x: i32, y: i32) {
    fill_rect(fb, x, y, 10, 10, 0x101321);
    stroke_rect(fb, x, y, 10, 10, 0xFFD23F);
    fill_rect(fb, x + 3, y + 1, 4, 2, 0xFFF7B8);
    fill_rect(fb, x + 2, y + 3, 6, 5, 0xFFB042);
    fill_rect(fb, x + 3, y + 4, 3, 3, 0xFFF2A6);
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
    fill_rect(fb, cx - 10, by - 12, 20, 12, OUTLINE);
    fill_rect(fb, cx - 9, by - 11, 18, 10, 0x4E4663);
    fill_rect(fb, cx - 11, by - 13, 22, 3, 0x9C94B8);

    let bob = ((tick as f32 * 0.1).sin() * 3.0) as i32;
    let iy = by - 30 + bob;
    let glow = match kind {
        PedestalKind::Relic(it) => it.color(),
        PedestalKind::HeartPotion => 0xFF5A8A,
        PedestalKind::SoulOrb => 0x5CEBFF,
        PedestalKind::NovaFlask => 0xFFD23F,
    };
    fill_rect_alpha(fb, cx - 8, iy - 3, 16, 16, glow, 75);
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
