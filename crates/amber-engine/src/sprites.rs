//! Crisp original pixel art for the Amber Mage (orange hooded robes),
//! Mega Man-homage enemies, Iron Sentinel boss, relics, and projectiles.

use crate::font::{fill_rect, fill_rect_alpha, stroke_rect};
use crate::items::{draw_item_icon, ItemId};

const OUTLINE: u32 = 0x170E1A;
const ROBE_HI: u32 = 0xFFA233;   // bright saffron orange highlight
const ROBE_MID: u32 = 0xE6641A;  // iconic rich tangerine mage robe
const ROBE_DEEP: u32 = 0xA63612; // deep burnt-orange robe folds
const GOLD: u32 = 0xFFE26A;      // hood/hem gold trim
const HOOD_DARK: u32 = 0x1E1226; // mysterious shadow inside hood
const EYE_CYAN: u32 = 0x7CF3FF;  // glowing arcane eyes

/// Draw the orange-robed Amber Mage centered at `cx`, boots at `by`.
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
    let dir = if facing_right { 1 } else { -1 };
    let bob = if running && on_ground { ((tick / 5) % 2) as i32 } else { 0 };
    let y0 = by - 22 + bob;

    // Ground shadow
    if on_ground {
        fill_rect_alpha(fb, cx - 8, by - 1, 16, 3, 0x07040C, 120);
    }

    // Charge aura (Sunfire Core!)
    if charge_level > 0 {
        let pulse = (tick / 2) % 2 == 0;
        let aura_col = if charge_level >= 2 {
            if pulse { 0xFFF7B8 } else { 0xFF7B29 }
        } else {
            if pulse { 0xFFD23F } else { 0xE6641A }
        };
        stroke_rect(fb, cx - 11, y0 - 2, 22, 25, aura_col);
    }

    let r_hi = if hurt_flash { 0xFFFFFF } else { ROBE_HI };
    let r_mid = if hurt_flash { 0xFF8888 } else { ROBE_MID };
    let r_deep = if hurt_flash { 0xC93636 } else { ROBE_DEEP };

    // Pointed wizard hood tip curving slightly backward
    fill_rect(fb, cx - dir * 7, y0 + 1, 5, 4, OUTLINE);
    fill_rect(fb, cx - dir * 6, y0 + 2, 3, 2, r_deep);

    // Hood silhouette
    fill_rect(fb, cx - 6, y0, 12, 10, OUTLINE);
    fill_rect(fb, cx - 5, y0 + 1, 10, 8, r_mid);
    fill_rect(fb, cx - 4, y0 + 1, 8, 2, r_hi);

    // Dark face shadow inside hood + glowing eyes!
    let fx = cx + dir * 2;
    fill_rect(fb, fx - 4, y0 + 3, 7, 5, HOOD_DARK);
    let eye_col = if charge_level >= 2 { 0xFFF7B8 } else if casting { 0xFFFFFF } else { EYE_CYAN };
    fill_rect(fb, fx - 2, y0 + 4, 2, 2, eye_col);
    fill_rect(fb, fx + 1, y0 + 4, 2, 2, eye_col);

    // Flowing orange robe body & gold trim
    let flare = if !on_ground || dashing { 2 } else { 0 };
    fill_rect(fb, cx - 7 - flare / 2, y0 + 9, 14 + flare, 11, OUTLINE);
    fill_rect(fb, cx - 6 - flare / 2, y0 + 9, 12 + flare, 10, r_mid);
    fill_rect(fb, cx - 5, y0 + 9, 4, 9, r_hi);
    // Gold sash & hem stripe
    fill_rect(fb, cx - 6 - flare / 2, y0 + 17, 12 + flare, 2, GOLD);
    fill_rect(fb, cx - 5, y0 + 11, 10, 1, GOLD);
    // Scarf fold
    fill_rect(fb, cx - 6, y0 + 9, 12, 2, r_hi);

    // Little boots peeking out
    let stride = if running && on_ground && (tick / 5) % 2 == 0 { 2 } else { 0 };
    fill_rect(fb, cx - 5 - stride, by - 3, 4, 3, 0x3D1F14);
    fill_rect(fb, cx + 1 + stride, by - 3, 4, 3, 0x3D1F14);

    // Raised focus wand / casting crystal!
    let wx = cx + dir * (if casting { 10 } else { 8 });
    let wy = y0 + if dashing { 11 } else { 10 };
    fill_rect(fb, cx + dir * 4, wy + 1, if dir > 0 { wx - (cx + 4) } else { (cx - 4) - wx }, 2, 0x7A4924);
    let gem_col = if charge_level >= 2 { 0xFFF7B8 } else if casting { 0xFFFFFF } else { 0x5CEBFF };
    fill_rect(fb, wx - 1, wy - 1, 4, 4, OUTLINE);
    fill_rect(fb, wx, wy, 2, 2, gem_col);
}

pub fn draw_hardhat(fb: &mut [u32], cx: i32, by: i32, shielded: bool, chilled: bool, tick: u32) {
    let h = if shielded { 12 } else { 17 };
    let y0 = by - h;
    let dome_hi = if chilled { 0x9DEFFF } else { 0xFFE55C };
    let dome_mid = if chilled { 0x3DA6E8 } else { 0xE59B20 };
    // Feet
    let step = if !shielded && (tick / 8) % 2 == 0 { 1 } else { 0 };
    fill_rect(fb, cx - 7, by - 3 + step, 5, 3, 0x382018);
    fill_rect(fb, cx + 2, by - 3 - step, 5, 3, 0x382018);
    // Dome helmet
    fill_rect(fb, cx - 9, y0 + 2, 18, 9, OUTLINE);
    fill_rect(fb, cx - 7, y0, 14, 11, OUTLINE);
    fill_rect(fb, cx - 8, y0 + 3, 16, 7, dome_mid);
    fill_rect(fb, cx - 6, y0 + 1, 12, 4, dome_hi);
    // Emblem cross on helmet
    fill_rect(fb, cx - 1, y0 + 2, 2, 5, 0xFFFFFF);
    fill_rect(fb, cx - 3, y0 + 4, 6, 1, 0xFFFFFF);
    if !shielded {
        fill_rect(fb, cx - 5, y0 + 10, 10, 4, 0x201526);
        fill_rect(fb, cx - 3, y0 + 11, 2, 2, 0xFFFFFF);
        fill_rect(fb, cx + 1, y0 + 11, 2, 2, 0xFFFFFF);
    }
}

pub fn draw_gargoyle(fb: &mut [u32], cx: i32, by: i32, facing_right: bool, chilled: bool, charge: u8) {
    let dir = if facing_right { 1 } else { -1 };
    let y0 = by - 22;
    let body = if chilled { 0x5BA8C9 } else { 0x7A738E };
    let hi = if chilled { 0xB8F0FF } else { 0xB4ACCF };
    fill_rect(fb, cx - 8, y0 + 4, 16, 18, OUTLINE);
    fill_rect(fb, cx - 7, y0 + 5, 14, 16, body);
    fill_rect(fb, cx - 6, y0 + 5, 12, 4, hi);
    // Horns
    fill_rect(fb, cx - 7, y0, 3, 5, OUTLINE);
    fill_rect(fb, cx + 4, y0, 3, 5, OUTLINE);
    // Glowing eye
    let eye_col = if charge > 55 { 0xFFF2A6 } else { 0xFF5A5A };
    fill_rect(fb, cx + dir * 2 - 1, y0 + 9, 4, 3, eye_col);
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

pub fn draw_slime(fb: &mut [u32], cx: i32, by: i32, vy: f32, chilled: bool) {
    let stretch = if vy < -0.5 { 3 } else if vy > 0.5 { -1 } else { 0 };
    let w = 18 - stretch;
    let h = 14 + stretch;
    let y0 = by - h;
    let c1 = if chilled { 0x45B8E8 } else { 0x3FD67A };
    let c2 = if chilled { 0xB8F8FF } else { 0xA8FFBE };
    fill_rect(fb, cx - w / 2, y0, w, h, OUTLINE);
    fill_rect(fb, cx - w / 2 + 1, y0 + 1, w - 2, h - 2, c1);
    fill_rect(fb, cx - w / 2 + 2, y0 + 2, w - 6, 3, c2);
    fill_rect(fb, cx - 4, y0 + 6, 2, 3, OUTLINE);
    fill_rect(fb, cx + 2, y0 + 6, 2, 3, OUTLINE);
}

pub fn draw_iron_sentinel(fb: &mut [u32], cx: i32, by: i32, chilled: bool, hurt: bool, tick: u32) {
    let w = 36;
    let h = 42;
    let x0 = cx - w / 2;
    let y0 = by - h;
    let armor = if hurt { 0xFFFFFF } else if chilled { 0x4EAAD4 } else { 0x8C3D4B };
    let trim = if hurt { 0xFFF2A6 } else { 0xE69B3A };
    let hi = if chilled { 0xB8F0FF } else { 0xC96C7A };

    // Big armored boots
    fill_rect(fb, x0 + 2, by - 7, 13, 7, OUTLINE);
    fill_rect(fb, x0 + 21, by - 7, 13, 7, OUTLINE);
    fill_rect(fb, x0 + 3, by - 6, 11, 5, trim);
    fill_rect(fb, x0 + 22, by - 6, 11, 5, trim);
    // Torso
    fill_rect(fb, x0, y0 + 6, w, h - 13, OUTLINE);
    fill_rect(fb, x0 + 2, y0 + 8, w - 4, h - 17, armor);
    fill_rect(fb, x0 + 3, y0 + 9, w - 6, 5, hi);
    // Crown & visor
    fill_rect(fb, x0 + 5, y0, w - 10, 8, OUTLINE);
    fill_rect(fb, x0 + 7, y0 + 2, w - 14, 5, trim);
    let visor = if (tick / 6) % 2 == 0 { 0x7CF3FF } else { 0xFFF2A6 };
    fill_rect(fb, x0 + 8, y0 + 15, w - 16, 6, HOOD_DARK);
    fill_rect(fb, x0 + 10, y0 + 17, w - 20, 3, visor);
    // Shoulder pauldrons
    fill_rect(fb, x0 - 4, y0 + 10, 7, 12, OUTLINE);
    fill_rect(fb, x0 + w - 3, y0 + 10, 7, 12, OUTLINE);
    fill_rect(fb, x0 - 3, y0 + 11, 5, 10, trim);
    fill_rect(fb, x0 + w - 2, y0 + 11, 5, 10, trim);
}

pub fn draw_pedestal(fb: &mut [u32], cx: i32, by: i32, item: ItemId, tick: u32) {
    // Stone altar
    fill_rect(fb, cx - 10, by - 12, 20, 12, OUTLINE);
    fill_rect(fb, cx - 9, by - 11, 18, 10, 0x4E4663);
    fill_rect(fb, cx - 11, by - 13, 22, 3, 0x9C94B8);
    // Floating glowing relic
    let bob = ((tick as f32 * 0.1).sin() * 3.0) as i32;
    let iy = by - 30 + bob;
    fill_rect_alpha(fb, cx - 8, iy - 3, 16, 16, item.color(), 75);
    draw_item_icon(fb, cx - 5, iy, item);
}
