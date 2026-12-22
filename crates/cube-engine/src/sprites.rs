//! Crisp 16-bit/32-bit twilight gothic pixel-art sprites (`480×270`) for THE CUBE:
//! - THE CUBE (glossy cyan ice block, wraparound shades, Ice-Skate lean, 3 chunky filled
//!   triangular Frost Spikes on the 1 active `SpikeFace`!)
//! - **ASHTON** (The Cube's cool, annoyed rival in a slate trench-coat & crimson scarf!)
//! - Cryo Font, Tarnished Bell, Iron-Rime Barrier, Gate Lever, Ash Coffer, Memorial Stele,
//!   Merchant Pilgrim, Ash Husk, Censer Wisp, Shield Acolyte, Kiln Brute, and The Kiln Warden!

use crate::font::{draw_text_centered, fill_rect, put_px};
use crate::gfx::{
    draw_line, draw_ring, fill_circle, fill_ellipse_alpha, fill_triangle, radial_glow,
};
use crate::items::draw_item_icon;
use crate::rooms::{PedestalKind, RoomKind};
use crate::types::SpikeFace;

const INK: u32 = 0x120B18;
const GOLD: u32 = 0xE6C068;
const WOOD_HI: u32 = 0x9E6840;

fn draw_sprite<F>(fb: &mut [u32], cx: i32, by: i32, flip_x: bool, rows: &[&str], palette: F)
where
    F: Fn(char) -> Option<u32>,
{
    let h = rows.len() as i32;
    if h == 0 {
        return;
    }
    let w = rows[0].len() as i32;
    let x0 = cx - w / 2;
    let y0 = by - h;
    for (ri, row) in rows.iter().enumerate() {
        let py = y0 + ri as i32;
        for (ci, ch) in row.chars().enumerate() {
            if ch == '.' || ch == ' ' {
                continue;
            }
            let Some(col) = palette(ch) else { continue };
            let px = x0 + if flip_x { w - 1 - ci as i32 } else { ci as i32 };
            put_px(fb, px, py, col);
        }
    }
}

/// Chunky filled triangular icicle spike with dark ink outline & crisp white highlight edge!
fn draw_icicle_wedge(fb: &mut [u32], bx0: i32, by0: i32, bx1: i32, by1: i32, tx: i32, ty: i32) {
    let ox = (tx - (bx0 + bx1) / 2).signum();
    let oy = (ty - (by0 + by1) / 2).signum();
    fill_triangle(fb, bx0 - oy, by0 - ox, bx1 + oy, by1 + ox, tx + ox, ty + oy, 0x102236);
    fill_triangle(fb, bx0, by0, bx1, by1, tx, ty, 0x7CE3FF);
    draw_line(fb, bx0, by0, tx, ty, 1, 0xE8FCFF);
    put_px(fb, tx, ty, 0xFFFFFF);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_the_cube(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    on_ground: bool,
    skating: bool,
    sliding: bool,
    heavy: bool,
    spikes_out: bool,
    spike_face: SpikeFace,
    hurt_flash: bool,
    squash: f32,
    shade_glint: u8,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let sq = squash.clamp(-0.42, 0.42);
    let hw = (11.0 * (1.0 - sq * 0.50)).round() as i32;
    let h = (23.0 * (1.0 + sq * 0.50)).round() as i32;
    let cy = by - h / 2;
    let lean = if sliding {
        dir * 2
    } else if skating {
        dir * 2
    } else {
        0
    };
    let x0 = cx - hw + lean / 2;
    let y0 = by - h;

    if on_ground {
        fill_ellipse_alpha(fb, cx, by - 1, hw + 2, 3, 0x05030B, 145);
    }

    if sliding {
        let acol = if heavy { 0x9DEFFF } else { 0x4CE3FF };
        radial_glow(fb, cx, cy, if heavy { 26 } else { 20 }, acol, if heavy { 78 } else { 52 });
        if heavy {
            draw_ring(fb, cx, cy, hw + 4 + ((tick / 2) % 3) as i32, 1, 0xC8F8FF, 145);
        }
    } else {
        radial_glow(fb, cx, cy, if skating { 22 } else { 18 }, if skating { 0x9DEFFF } else { 0x5CEBFF }, if skating { 56 } else { 34 });
    }

    // 3 chunky triangular Frost Spikes ONLY on the 1 active cardinal face!
    if spikes_out {
        let tip = if sliding { 10 } else { 8 };
        match spike_face {
            SpikeFace::Right => {
                let rx = x0 + hw * 2 - 1;
                for &off in &[-7, 0, 7] {
                    draw_icicle_wedge(fb, rx, cy + off - 3, rx, cy + off + 3, rx + tip, cy + off);
                }
            }
            SpikeFace::Left => {
                let lx = x0 + 1;
                for &off in &[-7, 0, 7] {
                    draw_icicle_wedge(fb, lx, cy + off - 3, lx, cy + off + 3, lx - tip, cy + off);
                }
            }
            SpikeFace::Up => {
                let uy = y0 + 1;
                for &off in &[-6, 0, 6] {
                    draw_icicle_wedge(fb, cx + off - 3, uy, cx + off + 3, uy, cx + off, uy - tip);
                }
            }
            SpikeFace::Down => {
                let dy = by - 1;
                for &off in &[-6, 0, 6] {
                    draw_icicle_wedge(fb, cx + off - 3, dy, cx + off + 3, dy, cx + off, dy + tip);
                }
            }
        }
    }

    let (edge, hi, mid, deep) = if hurt_flash {
        (0xFF6B6B, 0xFFFFFF, 0xFFB0B0, 0xD94A4A)
    } else if skating {
        // Glossy frozen shell sheen makes Slick mode unmistakably readable even standing still!
        (0xE8FCFF, 0xFFFFFF, 0x9DEFFF, 0x3FB8E8)
    } else {
        (0x162C42, 0xE6FCFF, 0x7CE3FF, 0x2B95CC)
    };

    fill_rect(fb, x0, y0 + 2, hw * 2, h - 4, edge);
    fill_rect(fb, x0 + 2, y0, hw * 2 - 4, h, edge);
    fill_rect(fb, x0 + 1, y0 + 2, hw * 2 - 2, h - 4, mid);
    fill_rect(fb, x0 + 2, y0 + 1, hw * 2 - 4, h - 2, mid);
    fill_rect(fb, x0 + 2, by - 6, hw * 2 - 4, 4, deep);
    fill_rect(fb, if dir > 0 { x0 + 2 } else { x0 + hw * 2 - 5 }, y0 + 4, 3, h - 9, deep);
    fill_rect(fb, x0 + 2, y0 + 2, hw * 2 - 5, 3, hi);
    fill_rect(fb, x0 + 2, y0 + 2, 3, h - 8, hi);
    draw_line(fb, x0 + 3, y0 + h - 7, x0 + hw * 2 - 6, y0 + 4, 1, 0xC8F8FF);
    put_px(fb, x0 + 3, y0 + 3, 0xFFFFFF);
    put_px(fb, x0 + 4, y0 + 3, 0xFFFFFF);

    // Jet-black sunglasses
    let sy = y0 + (h / 3) + 1;
    let gx = x0 + hw + dir * 2;
    fill_rect(fb, x0 + 2, sy, hw * 2 - 4, 2, 0x0C0814);
    fill_rect(fb, gx - 8, sy - 1, 7, 5, 0x0B0812);
    fill_rect(fb, gx - 7, sy + 3, 5, 1, 0x262038);
    fill_rect(fb, gx + 1, sy - 1, 7, 5, 0x0B0812);
    fill_rect(fb, gx + 2, sy + 3, 5, 1, 0x262038);
    let glint_col = if shade_glint > 0 || (tick / 28) % 7 == 0 { 0xFFFFFF } else { 0x8CEFFF };
    put_px(fb, gx - 6, sy, glint_col);
    put_px(fb, gx - 5, sy + 1, glint_col);
    put_px(fb, gx + 3, sy, glint_col);
    put_px(fb, gx + 4, sy + 1, glint_col);
}

/// Renders The Cube with world-aligned glow/speed-lines and a RotSprite-style Scale2x
/// rotated body anchored at the foot pivot `(cx, by)` so slopes and jump arcs feel smooth!
#[allow(clippy::too_many_arguments)]
pub fn draw_the_cube_rotated(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    on_ground: bool,
    skating: bool,
    sliding: bool,
    heavy: bool,
    spikes_out: bool,
    spike_face: SpikeFace,
    hurt_flash: bool,
    squash: f32,
    shade_glint: u8,
    angle: f32,
    tick: u32,
) {
    if angle.abs() < 0.03 {
        draw_the_cube(
            fb, cx, by, facing_right, on_ground, skating, sliding, heavy, spikes_out,
            spike_face, hurt_flash, squash, shade_glint, tick,
        );
        return;
    }

    let dir = if facing_right { 1 } else { -1 };
    let sq = squash.clamp(-0.42, 0.42);
    let hw = (11.0 * (1.0 - sq * 0.50)).round() as i32;
    let h = (23.0 * (1.0 + sq * 0.50)).round() as i32;
    let cy = by - h / 2;

    // Keep radial glow & speed lines world-aligned so lighting doesn't spin awkwardly!
    if sliding {
        let acol = if heavy { 0x9DEFFF } else { 0x4CE3FF };
        radial_glow(fb, cx, cy, if heavy { 26 } else { 20 }, acol, if heavy { 78 } else { 52 });
        if heavy {
            draw_ring(fb, cx, cy, hw + 4 + ((tick / 2) % 3) as i32, 1, 0xC8F8FF, 145);
        }
    } else {
        radial_glow(fb, cx, cy, if skating { 22 } else { 18 }, if skating { 0x9DEFFF } else { 0x5CEBFF }, if skating { 56 } else { 34 });
    }

    crate::gfx::capture_and_blit_rotated(fb, cx, by, angle, 56, 56, 28, 40, |pfb, px, py| {
        let lean = if sliding || skating { dir * 2 } else { 0 };
        let x0 = px - hw + lean / 2;
        let y0 = py - h;
        let pcy = py - h / 2;

        if spikes_out {
            let tip = if sliding { 10 } else { 8 };
            match spike_face {
                SpikeFace::Right => {
                    let rx = x0 + hw * 2 - 1;
                    for &off in &[-7, 0, 7] {
                        draw_icicle_wedge(pfb, rx, pcy + off - 3, rx, pcy + off + 3, rx + tip, pcy + off);
                    }
                }
                SpikeFace::Left => {
                    let lx = x0 + 1;
                    for &off in &[-7, 0, 7] {
                        draw_icicle_wedge(pfb, lx, pcy + off - 3, lx, pcy + off + 3, lx - tip, pcy + off);
                    }
                }
                SpikeFace::Up => {
                    let uy = y0 + 1;
                    for &off in &[-6, 0, 6] {
                        draw_icicle_wedge(pfb, px + off - 3, uy, px + off + 3, uy, px + off, uy - tip);
                    }
                }
                SpikeFace::Down => {
                    let dy = py - 1;
                    for &off in &[-6, 0, 6] {
                        draw_icicle_wedge(pfb, px + off - 3, dy, px + off + 3, dy, px + off, dy + tip);
                    }
                }
            }
        }

        let (edge, hi, mid, deep) = if hurt_flash {
            (0xFF6B6B, 0xFFFFFF, 0xFFB0B0, 0xD94A4A)
        } else if skating {
            (0xE8FCFF, 0xFFFFFF, 0x9DEFFF, 0x3FB8E8)
        } else {
            (0x162C42, 0xE6FCFF, 0x7CE3FF, 0x2B95CC)
        };
        fill_rect(pfb, x0, y0 + 2, hw * 2, h - 4, edge);
        fill_rect(pfb, x0 + 2, y0, hw * 2 - 4, h, edge);
        fill_rect(pfb, x0 + 1, y0 + 2, hw * 2 - 2, h - 4, mid);
        fill_rect(pfb, x0 + 2, y0 + 1, hw * 2 - 4, h - 2, mid);
        fill_rect(pfb, x0 + 2, py - 6, hw * 2 - 4, 4, deep);
        fill_rect(pfb, if dir > 0 { x0 + 2 } else { x0 + hw * 2 - 5 }, y0 + 4, 3, h - 9, deep);
        fill_rect(pfb, x0 + 2, y0 + 2, hw * 2 - 5, 3, hi);
        fill_rect(pfb, x0 + 2, y0 + 2, 3, h - 8, hi);
        draw_line(pfb, x0 + 3, y0 + h - 7, x0 + hw * 2 - 6, y0 + 4, 1, 0xC8F8FF);
        put_px(pfb, x0 + 3, y0 + 3, 0xFFFFFF);
        put_px(pfb, x0 + 4, y0 + 3, 0xFFFFFF);

        let sy = y0 + (h / 3) + 1;
        let gx = x0 + hw + dir * 2;
        fill_rect(pfb, x0 + 2, sy, hw * 2 - 4, 2, 0x0C0814);
        fill_rect(pfb, gx - 8, sy - 1, 7, 5, 0x0B0812);
        fill_rect(pfb, gx - 7, sy + 3, 5, 1, 0x262038);
        fill_rect(pfb, gx + 1, sy - 1, 7, 5, 0x0B0812);
        fill_rect(pfb, gx + 2, sy + 3, 5, 1, 0x262038);
        let glint_col = if shade_glint > 0 || (tick / 28) % 7 == 0 { 0xFFFFFF } else { 0x8CEFFF };
        put_px(pfb, gx - 6, sy, glint_col);
        put_px(pfb, gx - 5, sy + 1, glint_col);
        put_px(pfb, gx + 3, sy, glint_col);
        put_px(pfb, gx + 4, sy + 1, glint_col);
    });
}

pub fn draw_cube_portrait(fb: &mut [u32], x: i32, y: i32, rising: bool) {
    fill_rect(fb, x, y, 28, 28, 0x101321);
    fill_rect(fb, x + 1, y + 1, 26, 26, 0x1A2238);
    draw_the_cube(
        fb,
        x + 14,
        y + 25,
        true,
        false,
        false,
        false,
        false,
        false,
        SpikeFace::Right,
        false,
        0.0,
        if rising { 6 } else { 0 },
        0,
    );
}

// --- ASHTON: Tall, cool, annoyed celebrity rival in a dark slate trench-coat & crimson scarf ---
const ASHTON_SPRITE: &[&str] = &[
    "......oooooo........",
    ".....oSSSSSSo.......",
    "....oSSSSSHSSo......",
    "....oSSSHHHSSo......",
    "....oSSFFFFFESo.....",
    "....oSSFFFFFESo.....",
    ".....oSFFFFFFo......",
    "....ooRRRRRRRRoo....",
    "...oRRRRrrrrRRRRo...",
    "...oRRRrrrrrrRRRo...",
    "..oRRCCCDDDDCCCCRo..",
    "..oRCCCDDDDDCCCCRo..",
    "..oCCCCDDDDDCCCCCo..",
    "..oCCCCDMDDMDCCCCo..",
    "..oCCCDDDMMDDDCDCo..",
    "..oCCCDDDDDDDDCCCo..",
    "..oCCCDDDDDDDDCCCo..",
    "..oCCDDDDDDDDDCCCo..",
    "..oCDDDDDDDDDDDCCo..",
    "...oCDDDDDDDDDCCo...",
    "...oCDDDDDDDDDCCo...",
    "...oCDDDDooDDDDCo...",
    "...oCDDDDo.oDDCDo...",
    "...oCDDDDo.oDDCDo...",
    "...oCDDDDo.oDDCDo...",
    "...oDDDDDo.oDDDDDo..",
    "...oKKKKKo.oKKKKKo..",
    "...oooooo...oooooo..",
];

pub fn draw_ashton(fb: &mut [u32], cx: i32, by: i32, facing_right: bool, tick: u32) {
    let bob = ((tick / 36) % 2) as i32;
    let sway = ((tick / 18) % 2) as i32;
    let sdir = if facing_right { -1 } else { 1 };
    radial_glow(fb, cx, by - 16, 22, 0xC94252, 30);
    fill_ellipse_alpha(fb, cx, by - 1, 10, 2, 0x05030B, 140);
    // Flowing crimson celebrity scarf tail
    draw_line(fb, cx + sdir * 4, by - 20 + bob, cx + sdir * 13, by - 16 + sway, 2, 0xB83244);
    draw_line(fb, cx + sdir * 12, by - 16 + sway, cx + sdir * 17, by - 12 + sway, 1, 0xE65C6E);
    draw_sprite(fb, cx, by + bob, !facing_right, ASHTON_SPRITE, |ch| match ch {
        'o' => Some(INK),
        'S' => Some(0xDCE6F5), // Cool silver-white hair
        'H' => Some(0x9AA8BF),
        'F' => Some(0xE8C8B8),
        'E' => Some(0x181326),
        'R' => Some(0xE0485A), // Crimson celebrity scarf
        'r' => Some(0x8F2434),
        'C' => Some(0x4E5473), // Slate trench-coat
        'D' => Some(0x282B3D),
        'M' => Some(0x7C85AB),
        'K' => Some(0x191524),
        _ => None,
    });
}

pub fn draw_ashton_portrait(fb: &mut [u32], x: i32, y: i32) {
    fill_rect(fb, x, y, 28, 28, 0x100E1C);
    fill_rect(fb, x + 1, y + 1, 26, 26, 0x261B2E);
    // Draw cropped head + crimson scarf cleanly inside the portrait frame
    draw_sprite(fb, x + 14, y + 26, true, &ASHTON_SPRITE[..16], |ch| match ch {
        'o' => Some(INK),
        'S' => Some(0xDCE6F5),
        'H' => Some(0x9AA8BF),
        'F' => Some(0xE8C8B8),
        'E' => Some(0x181326),
        'R' => Some(0xE0485A),
        'r' => Some(0x8F2434),
        'C' => Some(0x4E5473),
        'D' => Some(0x282B3D),
        'M' => Some(0x7C85AB),
        _ => None,
    });
}

pub fn draw_cryo_font(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    radial_glow(fb, cx, by - 22, 46, 0x62D8FF, 58);
    fill_ellipse_alpha(fb, cx, by - 1, 18, 3, 0x05030B, 145);
    fill_rect(fb, cx - 15, by - 5, 30, 5, INK);
    fill_rect(fb, cx - 14, by - 4, 28, 3, 0x2F3B4F);
    fill_rect(fb, cx - 9, by - 14, 18, 10, INK);
    fill_rect(fb, cx - 8, by - 13, 16, 8, 0x3D4C66);
    fill_rect(fb, cx - 17, by - 20, 34, 7, INK);
    fill_rect(fb, cx - 16, by - 19, 32, 5, 0x52678A);
    fill_rect(fb, cx - 14, by - 20, 28, 2, 0x9DEFFF);
    for m in 0..4i32 {
        let lift = (tick as i32 / 3 + m * 9) % 24;
        let sway = (((tick as f32 * 0.08) + m as f32 * 1.7).sin() * 4.0) as i32;
        let a = (170 - lift * 6).max(20) as u32;
        fill_ellipse_alpha(fb, cx - 6 + m * 4 + sway, by - 23 - lift, 4, 3, 0xC8F8FF, a);
    }
}

pub fn draw_tarnished_bell(fb: &mut [u32], cx: i32, cy: i32, r: i32, flash: u8, tick: u32) {
    let sway = if flash > 0 { (((tick as i32) * 3) % 5) - 2 } else { 0 };
    let bx = cx + sway;
    for ly in (cy - 34..cy - r).step_by(5) {
        fill_rect(fb, cx - 1, ly, 2, 4, 0x4A465C);
    }
    let glow_c = if flash > 0 { 0xFFF2A6 } else { 0x7CF3FF };
    radial_glow(fb, bx, cy, r + 13, glow_c, if flash > 0 { 110 } else { 42 });
    let body = if flash > 0 { 0xFFF2B2 } else { 0x9C7D46 };
    let shade = if flash > 0 { 0xFFD266 } else { 0x5E4826 };
    fill_circle(fb, bx, cy - 2, r - 1, INK);
    fill_circle(fb, bx, cy - 2, r - 2, body);
    fill_rect(fb, bx - r - 1, cy + 2, (r + 1) * 2, 6, INK);
    fill_rect(fb, bx - r, cy + 2, r * 2, 4, body);
    fill_rect(fb, bx + 2, cy - 4, r - 3, 9, shade);
    fill_circle(fb, bx, cy + 8, 3, INK);
    fill_circle(fb, bx, cy + 8, 2, if flash > 0 { 0xFFFFFF } else { 0x7CF3FF });
    if flash > 0 {
        draw_ring(fb, bx, cy + 2, r + 5, 1, 0xFFF2A6, 195);
    }
}

pub fn draw_rime_barrier(fb: &mut [u32], cx: i32, by: i32, w: i32, h: i32, shake: u8, tick: u32) {
    let sx = if shake > 0 { ((tick as i32 * 5) % 5) - 2 } else { 0 };
    let x0 = cx - w / 2 + sx;
    let y0 = by - h;
    radial_glow(fb, cx + sx, by - h / 2, h / 2 + 8, 0x5CEBFF, 28);
    fill_rect(fb, x0, y0, w, h, INK);
    fill_rect(fb, x0 + 2, y0 + 2, w - 4, h - 4, 0x263C54);
    fill_rect(fb, x0 + 3, y0 + 3, 4, h - 6, 0x74B8D9);
    for ry in (y0 + 12..by - 8).step_by(18) {
        fill_rect(fb, x0, ry, w, 3, 0x1A1826);
        put_px(fb, x0 + 3, ry + 1, 0x8F94AD);
        put_px(fb, x0 + w - 4, ry + 1, 0x8F94AD);
    }
    draw_line(fb, x0 + 4, y0 + 8, x0 + w - 4, y0 + h / 2, 1, 0xC8F8FF);
    draw_line(fb, x0 + w - 4, y0 + h / 2, x0 + 5, by - 10, 1, 0xC8F8FF);
}

pub fn draw_gate_lever(fb: &mut [u32], cx: i32, by: i32, pulled: bool) {
    fill_ellipse_alpha(fb, cx, by - 1, 10, 2, 0x05030B, 130);
    let tip_x = if pulled { cx + 9 } else { cx - 9 };
    draw_line(fb, cx, by - 5, tip_x, by - 20, 3, INK);
    draw_line(fb, cx, by - 5, tip_x, by - 20, 1, if pulled { 0xFFE27A } else { 0x9C8970 });
    fill_circle(fb, tip_x, by - 21, 3, INK);
    fill_circle(fb, tip_x, by - 21, 2, if pulled { 0x57E37A } else { 0xD96B43 });
    if pulled {
        radial_glow(fb, tip_x, by - 21, 16, 0x57E37A, 65);
    }
    fill_rect(fb, cx - 8, by - 7, 16, 7, INK);
    fill_rect(fb, cx - 7, by - 6, 14, 5, 0x454159);
}

pub fn draw_ash_coffer(fb: &mut [u32], cx: i32, by: i32) {
    fill_ellipse_alpha(fb, cx, by - 1, 9, 2, 0x05030B, 120);
    fill_rect(fb, cx - 8, by - 13, 16, 13, INK);
    fill_rect(fb, cx - 7, by - 12, 14, 11, 0x4F382B);
    fill_rect(fb, cx - 7, by - 12, 14, 2, WOOD_HI);
    fill_rect(fb, cx - 7, by - 7, 14, 2, 0x221E2E);
    fill_rect(fb, cx - 1, by - 8, 3, 4, GOLD);
}

pub fn draw_rune_tablet(fb: &mut [u32], cx: i32, by: i32, near: bool, tick: u32) {
    fill_ellipse_alpha(fb, cx, by - 1, 12, 2, 0x06030A, 120);
    if near {
        radial_glow(fb, cx, by - 18, 26, 0x9DEFFF, 52);
    }
    fill_rect(fb, cx - 9, by - 28, 18, 28, INK);
    fill_circle(fb, cx, by - 26, 8, INK);
    fill_rect(fb, cx - 8, by - 26, 16, 25, 0x35314A);
    fill_circle(fb, cx, by - 26, 7, 0x4A4463);
    let rc = if near || (tick / 20) % 2 == 0 { 0xC8D8F0 } else { 0x625D80 };
    fill_rect(fb, cx - 5, by - 21, 10, 1, rc);
    fill_rect(fb, cx - 4, by - 17, 8, 1, rc);
    fill_rect(fb, cx - 5, by - 13, 9, 1, rc);
    fill_rect(fb, cx - 3, by - 9, 6, 1, rc);
}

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

pub fn draw_merchant(fb: &mut [u32], cx: i32, by: i32, tick: u32) {
    let bob = ((tick / 30) % 2) as i32;
    for &(ox, h) in &[(-24, 9), (-19, 6), (96, 8)] {
        let fl = ((tick as i32 / 5 + ox) % 2).abs();
        fill_rect(fb, cx + ox, by - h, 3, h, 0xE8DEC8);
        put_px(fb, cx + ox + 1, by - h - 2 - fl, 0xFFF7B8);
        radial_glow(fb, cx + ox + 1, by - h - 2, 18, 0xFFB042, 44);
    }
    fill_rect(fb, cx - 18, by - 3, 198, 4, 0x4A1828);
    fill_rect(fb, cx - 16, by - 2, 194, 1, GOLD);
    radial_glow(fb, cx, by - 20, 32, 0xFFB042, 42);
    fill_ellipse_alpha(fb, cx, by - 1, 12, 3, 0x06030A, 130);
    draw_sprite(fb, cx, by - 2 + bob, false, MERCHANT_SPRITE, |ch| match ch {
        'o' => Some(INK),
        'L' => Some(0x7D5EA6),
        'P' => Some(0x49316B),
        'D' => Some(0x2A1A42),
        'M' => Some(0x63438A),
        'S' => Some(0x7A262B),
        'R' => Some(0xB84239),
        'B' => Some(0x3B2322),
        'G' => Some(GOLD),
        'F' => Some(0x100817),
        'K' => Some(0x24161C),
        _ => None,
    });
}

pub fn draw_ash_husk(fb: &mut [u32], cx: i32, by: i32, facing_right: bool, hurt: bool, tick: u32) {
    let dir = if facing_right { 1 } else { -1 };
    let step = ((tick / 6) % 2) as i32;
    fill_ellipse_alpha(fb, cx, by - 1, 10, 2, 0x05030B, 130);
    for &lx in &[-7, -2, 3, 7] {
        let ly = if (lx + step) % 2 == 0 { 0 } else { 1 };
        draw_line(fb, cx + lx, by - 5, cx + lx + dir, by - 1 - ly, 1, INK);
    }
    fill_ellipse_alpha(fb, cx, by - 7, 10, 6, INK, 256);
    fill_ellipse_alpha(fb, cx, by - 7, 8, 5, if hurt { 0xFFFFFF } else { 0x3A3547 }, 256);
    fill_ellipse_alpha(fb, cx - dir * 2, by - 9, 6, 3, if hurt { 0xFFFFFF } else { 0x5C5570 }, 235);
    fill_rect(fb, cx + dir * 5 - 1, by - 7, 3, 2, 0xFF8838);
    put_px(fb, cx + dir * 5, by - 7, 0xFFF2A6);
}

pub fn draw_censer_wisp(fb: &mut [u32], cx: i32, cy: i32, hurt: bool, tick: u32) {
    let bob = ((tick as f32 * 0.11).sin() * 3.0) as i32;
    let y = cy + bob;
    radial_glow(fb, cx, y, 22, 0xFF9F43, 58);
    for ly in (y - 16..y - 7).step_by(4) {
        fill_rect(fb, cx, ly, 2, 3, 0x6E6882);
    }
    let drift = ((tick as f32 * 0.16).cos() * 3.0) as i32;
    fill_ellipse_alpha(fb, cx - drift, y - 11, 4, 3, 0x9E96B8, 110);
    fill_circle(fb, cx, y, 8, INK);
    fill_circle(fb, cx, y, 6, if hurt { 0xFFFFFF } else { 0x8F6B38 });
    fill_rect(fb, cx - 7, y - 1, 14, 3, if hurt { 0xFFFFFF } else { GOLD });
    fill_circle(fb, cx, y, 3, 0xFF7B29);
    put_px(fb, cx, y, 0xFFF7B8);
}

pub fn draw_shield_acolyte(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    facing_right: bool,
    hurt: bool,
    telegraph: bool,
    tick: u32,
) {
    let dir = if facing_right { 1 } else { -1 };
    let bob = ((tick / 16) % 2) as i32;
    fill_ellipse_alpha(fb, cx, by - 1, 11, 3, 0x05030B, 140);
    let robe = if hurt { 0xFFFFFF } else { 0x3D2E47 };
    let robe_hi = if hurt { 0xFFFFFF } else { 0x5E496E };
    fill_rect(fb, cx - 7, by - 22 + bob, 14, 21, INK);
    fill_rect(fb, cx - 6, by - 21 + bob, 12, 19, robe);
    fill_rect(fb, cx - dir * 5, by - 20 + bob, 4, 17, robe_hi);
    fill_triangle(fb, cx - 6, by - 21 + bob, cx + 6, by - 21 + bob, cx - dir * 2, by - 30 + bob, INK);
    fill_triangle(fb, cx - 5, by - 21 + bob, cx + 5, by - 21 + bob, cx - dir * 2, by - 28 + bob, robe_hi);
    put_px(fb, cx + dir * 3, by - 18 + bob, if telegraph { 0xFFFFFF } else { 0xFF7B29 });

    let sx = cx + dir * 8 + if telegraph { dir * 2 } else { 0 };
    fill_rect(fb, sx - 3, by - 25, 7, 25, INK);
    fill_rect(fb, sx - 2, by - 24, 5, 23, if hurt { 0xFFFFFF } else { 0x626A80 });
    fill_rect(fb, sx + if dir > 0 { 1 } else { -2 }, by - 23, 2, 21, 0x9BA6BF);
    put_px(fb, sx, by - 19, GOLD);
    put_px(fb, sx, by - 7, GOLD);
}

pub fn draw_kiln_brute(fb: &mut [u32], cx: i32, by: i32, hurt: bool, telegraph: bool, tick: u32) {
    let lift = if telegraph { -3 } else { ((tick / 20) % 2) as i32 };
    fill_ellipse_alpha(fb, cx, by - 1, 16, 4, 0x05030B, 155);
    if telegraph {
        radial_glow(fb, cx, by - 18, 30, 0xFF6B2B, 82);
    }
    let stone = if hurt { 0xFFFFFF } else { 0x38343F };
    let stone_hi = if hurt { 0xFFFFFF } else { 0x595363 };
    fill_rect(fb, cx - 11, by - 9, 8, 9, INK);
    fill_rect(fb, cx + 3, by - 9, 8, 9, INK);
    fill_rect(fb, cx - 10, by - 8, 6, 7, stone);
    fill_rect(fb, cx + 4, by - 8, 6, 7, stone);
    fill_rect(fb, cx - 14, by - 30 + lift, 28, 22, INK);
    fill_rect(fb, cx - 12, by - 28 + lift, 24, 19, stone);
    fill_rect(fb, cx - 11, by - 28 + lift, 22, 4, stone_hi);
    let glow = if telegraph { 0xFFF2A6 } else { 0xFF7B29 };
    draw_line(fb, cx - 6, by - 22 + lift, cx, by - 17 + lift, 2, glow);
    draw_line(fb, cx + 6, by - 23 + lift, cx, by - 17 + lift, 2, glow);
    fill_rect(fb, cx - 4, by - 25 + lift, 3, 2, 0xFFF2A6);
    fill_rect(fb, cx + 2, by - 25 + lift, 3, 2, 0xFFF2A6);
}

const KILN_WARDEN_SPRITE: &[&str] = &[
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
    "oHHMMGGGGMMoMMEEEEEEMoMMGGGGMMHHo.....",
    "oHMMMMMMMMMoMEWWWWWWEMoMMMMMMMMMHo....",
    "oDDMMMMMMMDoMMEEEEEEMoDMMMMMMMDDo.....",
    ".oDDGGGGDDDoMMDDDDDDMoDDDGGGGDDo......",
    ".oDDMHHMDDDoDDMEEEEMDoDDDMHHMDDo......",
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

pub fn draw_kiln_warden(fb: &mut [u32], cx: i32, by: i32, hurt: bool, telegraph: bool, tick: u32) {
    let squash = if telegraph { 4 } else { ((tick / 18) % 2) as i32 };
    if by >= 224 {
        fill_ellipse_alpha(fb, cx, by - 1, 23, 4, 0x05030B, 165);
    }
    radial_glow(fb, cx, by - 22 + squash, if telegraph { 42 } else { 32 }, 0xFF6B2B, if telegraph { 86 } else { 44 });
    let sway = ((tick as f32 * 0.12).sin() * 2.5) as i32;
    for row in 0..22i32 {
        let half = 11 + row / 3;
        let py = by - 26 + row + squash;
        let sx = (sway * row) / 22;
        fill_rect(fb, cx - half + sx, py, half * 2, 1, if row > 17 { 0x26121A } else { 0x451A26 });
    }
    let hx = cx + 22;
    let tilt = if telegraph { -6 } else { 0 };
    draw_line(fb, hx - 2, by - 2, hx + tilt, by - 48 + squash, 2, INK);
    draw_line(fb, hx - 2, by - 2, hx + tilt, by - 48 + squash, 1, 0x8F88A3);
    fill_triangle(fb, hx + tilt, by - 47 + squash, hx + tilt, by - 33 + squash, hx + tilt + 9, by - 40 + squash, 0xC8D0E0);
    let ember = if telegraph || (tick / 6) % 2 == 0 { 0xFF8838 } else { 0xD94E28 };
    draw_sprite(fb, cx, by + squash, false, KILN_WARDEN_SPRITE, |ch| {
        if hurt {
            return match ch {
                'o' => Some(0x5E1922),
                _ => Some(0xFFFFFF),
            };
        }
        match ch {
            'o' => Some(INK),
            'R' => Some(0xD8D0E8),
            'H' => Some(if telegraph { 0x9E5A4C } else { 0x6E6782 }),
            'M' => Some(if telegraph { 0x733B34 } else { 0x4A4459 }),
            'D' | 'B' => Some(0x282334),
            'G' => Some(if telegraph { 0xFFF2A6 } else { 0xC99A49 }),
            'F' => Some(0x100817),
            'E' => Some(ember),
            'W' => Some(0xFFF2B2),
            _ => None,
        }
    });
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

pub fn draw_door_emblem(fb: &mut [u32], ex: i32, ey: i32, dest_kind: RoomKind, glow_c: u32) {
    match dest_kind {
        RoomKind::Boss => {
            radial_glow(fb, ex, ey, 14, 0xFF2E4C, 65);
            fill_circle(fb, ex, ey - 1, 6, INK);
            fill_circle(fb, ex, ey - 1, 5, 0xE8E0D5);
            fill_rect(fb, ex - 3, ey + 3, 6, 3, INK);
            fill_rect(fb, ex - 2, ey + 3, 4, 2, 0xE8E0D5);
            fill_rect(fb, ex - 3, ey - 2, 2, 2, glow_c);
            fill_rect(fb, ex + 1, ey - 2, 2, 2, glow_c);
            put_px(fb, ex, ey + 1, INK);
        }
        RoomKind::Treasure => {
            radial_glow(fb, ex, ey, 13, 0xFFD23F, 52);
            fill_rect(fb, ex - 6, ey - 3, 12, 8, INK);
            fill_rect(fb, ex - 5, ey - 1, 10, 5, GOLD);
            fill_rect(fb, ex - 1, ey - 4, 3, 3, 0xFFF7B8);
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
    fill_rect(fb, cx - 9, by - 11, 18, 10, 0x35304A);
    fill_rect(fb, cx - 11, by - 13, 22, 3, 0x7A7296);

    let bob = ((tick as f32 * 0.1).sin() * 3.0) as i32;
    let iy = by - 30 + bob;
    let glow = match kind {
        PedestalKind::Relic(it) => it.color(),
        PedestalKind::SoulOrb => 0x5CEBFF,
    };
    radial_glow(fb, cx, iy + 5, 22, glow, 78);
    match kind {
        PedestalKind::Relic(it) => draw_item_icon(fb, cx - 5, iy, it),
        PedestalKind::SoulOrb => draw_soul_orb_icon(fb, cx - 5, iy),
    }

    if price > 0 {
        let pcol = if gold >= price { GOLD } else { 0xFF6B6B };
        draw_text_centered(fb, cx, by - 44, &format!("{price}G"), pcol, 1);
    }
}
