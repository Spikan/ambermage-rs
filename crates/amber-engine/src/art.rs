//! Handcrafted procedural pixel art layer for Amber Mage:
//! - Parallax biome backdrops with animated storytelling props (stained glass, aqueducts
//!   & dripping water, meshing brass gears, molten lava channels, golden astrolabe)
//! - Neighbor-aware auto-tiled stone masonry with running-bond bricks, beveled edges,
//!   moss/vines/stalactites, rivets, corbelled ledges, and specular spikes
//! - Subtle edge vignette so torches, spells, and silhouettes pop with real depth.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};
use crate::gfx::{
    draw_godray, draw_line, draw_moody_vignette, draw_ring, fill_circle, fill_ellipse_alpha,
    radial_glow,
};
use crate::rooms::{Biome, RoomKind, RoomTile, TILE};
use crate::world::WorldRoom;

#[inline]
fn tile_hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

#[inline]
fn tint(col: u32, delta: i32) -> u32 {
    let r = (((col >> 16) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let g = (((col >> 8) & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    let b = ((col & 0xFF) as i32 + delta).clamp(0, 255) as u32;
    (r << 16) | (g << 8) | b
}

/// Draw a pixelated spoked brass gear rotating smoothly at `(cx, cy)`.
fn draw_gear(fb: &mut [u32], cx: i32, cy: i32, r: i32, angle: f32, col: u32, hi: u32) {
    let r2 = r * r;
    let inner2 = (r - 4).max(2) * (r - 4).max(2);
    let hole2 = (r / 3).max(2) * (r / 3).max(2);
    for dy in -(r + 3)..=(r + 3) {
        let py = cy + dy;
        if !(0..SCREEN_H as i32).contains(&py) {
            continue;
        }
        for dx in -(r + 3)..=(r + 3) {
            let px = cx + dx;
            if !(0..SCREEN_W as i32).contains(&px) {
                continue;
            }
            let d2 = dx * dx + dy * dy;
            if d2 > (r + 3) * (r + 3) || d2 < hole2 {
                continue;
            }
            let a = (dy as f32).atan2(dx as f32) + angle;
            let tooth = ((a * 8.0).sin()) > 0.25;
            let spoke = ((a * 4.0).cos()).abs() < 0.28;
            let on_rim = d2 >= inner2 && d2 <= r2;
            let on_tooth = d2 > r2 && d2 <= (r + 3) * (r + 3) && tooth;
            if on_rim || on_tooth || (d2 < inner2 && spoke) {
                put_px(fb, px, py, if dy < -2 && dx < 2 { hi } else { col });
            }
        }
    }
}

/// Layered parallax backdrop unique to each of the 5 biomes (both horizontal & vertical!).
#[allow(clippy::too_many_arguments)]
pub fn draw_biome_backdrop(
    fb: &mut [u32],
    b: Biome,
    kind: RoomKind,
    tick: u32,
    cam_x: f32,
    cam_y: f32,
    sx_off: i32,
    sy_off: i32,
) {
    let par = -((cam_x * 0.16).round() as i32) + sx_off;
    let par_far = -((cam_x * 0.08).round() as i32) + sx_off;
    let par_y = -((cam_y * 0.12).round() as i32) + sy_off;

    // 1. Rich vertical sky/interior gradient with subtle banded depth
    for y in 0..SCREEN_H {
        let t = y as u32;
        let (r, g, bl) = match (kind, b.id) {
            (RoomKind::Boss, 4) => (36 + t / 11, 24 + t / 14, 50 + t / 12),
            (RoomKind::Boss, _) => (40 + t / 12, 15 + t / 22, 30 + t / 16),
            (_, 0) => (14 + t / 16, 18 + t / 16, 38 + t / 10), // Dusk Citadel
            (_, 1) => (8 + t / 24, 28 + t / 12, 38 + t / 10),  // Sunken Crypt
            (_, 2) => (26 + t / 14, 19 + t / 16, 13 + t / 22), // Clockwork Vault
            (_, 3) => (34 + t / 10, 14 + t / 22, 16 + t / 22), // Cinder Sanctum
            _ => (22 + t / 14, 18 + t / 18, 42 + t / 11),      // Solar Spire
        };
        let band = if (y / 16) % 2 == 0 { 0 } else { 2 };
        let col = ((r + band).min(255) << 16) | ((g + band).min(255) << 8) | (bl + band).min(255);
        fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill(col);
    }

    // 2. Subtle far masonry courses across back wall (gives castle texture immediately!)
    let brick_col = match b.id {
        0 => 0x262242,
        1 => 0x123842,
        2 => 0x33271B,
        3 => 0x331618,
        _ => 0x2C264A,
    };
    for row in 2..15i32 {
        let y = (row * 16 + par_y).rem_euclid(SCREEN_H as i32);
        fill_rect_alpha(fb, 0, y, SCREEN_W as i32, 1, 0x050308, 60);
        let x_shift = if row % 2 == 0 { 0 } else { 16 };
        for col_x in (0..SCREEN_W as i32 + 32).step_by(32) {
            let x = col_x + x_shift + (par_far % 32) - 16;
            fill_rect_alpha(fb, x, y, 1, 16, 0x050308, 55);
            if tile_hash(col_x / 32, row, b.id as u32 + 7) % 5 == 0 {
                fill_rect_alpha(fb, x + 2, y + 2, 28, 12, brick_col, 70);
            }
        }
    }

    // 3. Biome-specific parallax architecture & animated props
    match b.id {
        0 => {
            // Dusk Citadel: gothic arched lancet stained-glass windows + volumetric moonbeams + swaying banners
            for &wx in &[84, 240, 396] {
                let x = wx + par;
                radial_glow(fb, x, 92 + sy_off, 52, 0x5A76B5, 34);
                // Pointed lancet arch frame
                fill_rect(fb, x - 18, 56 + sy_off, 36, 94, 0x110C1E);
                fill_circle(fb, x, 58 + sy_off, 16, 0x110C1E);
                fill_rect_alpha(fb, x - 14, 62 + sy_off, 28, 84, 0x3C528A, 155);
                fill_circle(fb, x, 62 + sy_off, 13, 0x4E68A6);
                // Soft inner rose/gold stained glass glint
                fill_circle(fb, x, 62 + sy_off, 6, 0x7A9AD6);
                // Mullion crossbars
                fill_rect(fb, x - 1, 48 + sy_off, 2, 100, 0x161126);
                fill_rect(fb, x - 14, 92 + sy_off, 28, 2, 0x161126);
                fill_rect(fb, x - 14, 122 + sy_off, 28, 2, 0x161126);
                // True soft diagonal volumetric moonbeam!
                draw_godray(fb, x, 136 + sy_off, 24, 58, 128, 38, 0x7CF3FF, 28);
            }
            // Gently swaying heraldic amber banners between windows
            for &bx in &[162, 318] {
                let x = bx + par_far;
                let sway = ((tick as f32 * 0.05 + bx as f32 * 0.1).sin() * 2.0) as i32;
                fill_rect(fb, x - 10, 44 + sy_off, 20, 3, 0xC98D49);
                fill_rect(fb, x - 7, 47 + sy_off, 14, 48, 0x6E2019);
                fill_rect(fb, x - 5, 49 + sy_off, 10, 42, 0xA83D18);
                fill_ellipse_alpha(fb, x, 68 + sy_off, 3, 9, 0xFFD23F, 210);
                fill_rect(fb, x - 7 + sway, 95 + sy_off, 5, 8, 0x6E2019);
                fill_rect(fb, x + 2 + sway, 95 + sy_off, 5, 8, 0x6E2019);
            }
            // Drifting low cathedral mist
            for m in 0..5i32 {
                let mx = ((m * 110 + (tick as i32 / 3)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, mx, 234 + sy_off, 64, 14, 0x2C284A, 48);
            }
        }
        1 => {
            // Sunken Crypt: mossy arched stone aqueducts, iron chains, caustic glow & dripping water
            for &ax in &[70, 190, 310, 430] {
                let x = ax + par;
                fill_rect_alpha(fb, x - 24, 52 + sy_off, 12, 160, 0x0A1E24, 175);
                fill_rect_alpha(fb, x + 12, 52 + sy_off, 12, 160, 0x0A1E24, 175);
                fill_circle(fb, x, 58 + sy_off, 24, 0x0E2930);
                fill_circle(fb, x, 66 + sy_off, 14, 0x081C24);
                fill_rect_alpha(fb, x - 18, 60 + sy_off, 4, 24, 0x3D9970, 130);
                let cx = x + 32;
                for link in (40..136).step_by(8) {
                    fill_rect(fb, cx, link + sy_off, 2, 5, if (link / 8) % 2 == 0 { 0x4E7C85 } else { 0x264B52 });
                }
            }
            for d in 0..7u32 {
                let dx = ((d * 73 + 35) % 440) as i32 + 20 + par_far;
                let dy = 34 + (((tick * 2 + d * 41) % 202) as i32) + sy_off;
                draw_line(fb, dx, dy, dx, dy + 4, 1, 0x7CEEFF);
            }
            for wx in (0..SCREEN_W as i32).step_by(32) {
                let ph = ((tick as f32 * 0.08 + wx as f32 * 0.05).sin() * 6.0) as i32;
                radial_glow(fb, wx + 16, 232 + ph + sy_off, 28, 0x4CE3E8, 28);
            }
        }
        2 => {
            // Clockwork Vault: rotating shaded brass gears, volumetric amber dust shafts & conduits
            let a1 = tick as f32 * 0.015;
            let a2 = -(tick as f32) * 0.022;
            draw_godray(fb, 140 + par_far, 28 + sy_off, 26, 66, 210, 44, 0xFFB042, 22);
            draw_godray(fb, 340 + par_far, 28 + sy_off, 26, 66, 210, -44, 0xFFD23F, 20);
            draw_gear(fb, 112 + par_far, 118 + sy_off, 28, a1, 0x5E4728, 0xB88E4A);
            draw_gear(fb, 154 + par_far, 156 + sy_off, 17, a2, 0x785B33, 0xE0B462);
            draw_gear(fb, 368 + par_far, 108 + sy_off, 32, -a1 * 0.9, 0x543E24, 0xA88044);
            draw_gear(fb, 324 + par_far, 150 + sy_off, 19, a2 * 1.1, 0x785B33, 0xE0B462);
            for &px in &[56, 240, 424] {
                let x = px + par;
                fill_rect_alpha(fb, x - 6, 32 + sy_off, 12, 208, 0x261B12, 180);
                fill_rect_alpha(fb, x - 4, 32 + sy_off, 3, 208, 0x7A5B32, 140);
                for ry in (48..224).step_by(24) {
                    fill_rect(fb, x - 7, ry + sy_off, 14, 3, 0xA88044);
                }
            }
        }
        3 => {
            // Cinder Sanctum: jagged basalt pillars with pulsing magma veins & rising heat glow!
            for lx in (0..SCREEN_W as i32).step_by(40) {
                let pulse = 36 + (((tick as f32 * 0.09 + lx as f32 * 0.05).sin() * 14.0) as i32).max(0) as u32;
                radial_glow(fb, lx + 20, 244 + sy_off, 48, 0xFF5A1F, pulse);
            }
            for &px in &[64, 176, 304, 416] {
                let x = px + par;
                fill_rect_alpha(fb, x - 14, 32 + sy_off, 28, 208, 0x1E0D10, 195);
                fill_rect_alpha(fb, x - 10, 32 + sy_off, 5, 208, 0x4F2120, 130);
                let pulse = if ((tick / 8 + px as u32) % 3) == 0 { 0xFF9F43 } else { 0xC94726 };
                fill_rect_alpha(fb, x + 2, 72 + sy_off, 2, 110, pulse, 135);
            }
        }
        _ => {
            // Solar Spire: soaring gold columns, radiant circular astrolabe rings & cathedral god-rays!
            let cx = 240 + par_far;
            let cy = 120 + sy_off;
            radial_glow(fb, cx, cy, 86, 0xFFD23F, 48);
            draw_ring(fb, cx, cy, 46, 2, 0xE6C46A, 150);
            draw_ring(fb, cx, cy, 58, 1, 0xFFF2A6, 95);
            for k in 0..8 {
                let ang = tick as f32 * 0.012 + (k as f32 / 8.0) * std::f32::consts::TAU;
                let rx = cx + (ang.cos() * 46.0) as i32;
                let ry = cy + (ang.sin() * 46.0) as i32;
                fill_circle(fb, rx, ry, if k % 2 == 0 { 3 } else { 2 }, if k % 2 == 0 { 0xFFF7B8 } else { 0xE6C46A });
            }
            for &gx in &[110, 240, 370] {
                draw_godray(fb, gx + par_far, 18 + sy_off, 28, 72, 232, 34, 0xFFF2A6, 24);
            }
            for &px in &[54, 148, 332, 426] {
                let x = px + par;
                fill_rect_alpha(fb, x - 10, 32 + sy_off, 20, 208, 0x221B36, 185);
                fill_rect_alpha(fb, x - 2, 32 + sy_off, 4, 208, 0xE6C46A, 95);
            }
        }
    }
}

/// Draw neighbor-aware, textured masonry tiles with beveled edges, mortar, cracks & biome trim.
#[allow(clippy::too_many_arguments)]
pub fn draw_room_tiles(
    fb: &mut [u32],
    room: &WorldRoom,
    b: Biome,
    cam_x: i32,
    cam_y: i32,
    sx_off: i32,
    sy_off: i32,
    down_open: bool,
    tick: u32,
) {
    let rw = room.w as i32;
    let rh = room.h as i32;
    let at = |tx: i32, ty: i32| -> RoomTile {
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh {
            RoomTile::Solid
        } else {
            room.tiles[ty as usize * room.w + tx as usize]
        }
    };

    let tx0 = (cam_x / TILE - 1).max(0);
    let tx1 = ((cam_x + SCREEN_W as i32) / TILE + 1).min(rw - 1);
    let ty0 = (cam_y / TILE - 1).max(0);
    let ty1 = ((cam_y + SCREEN_H as i32) / TILE + 1).min(rh - 1);

    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            let t = room.tiles[ty as usize * room.w + tx as usize];
            let x = tx * TILE - cam_x + sx_off;
            let y = ty * TILE - cam_y + sy_off;
            match t {
                RoomTile::Solid => {
                    let h = tile_hash(tx, ty, b.id as u32 + 13);
                    let jitter = ((h % 13) as i32) - 6;
                    let base = tint(b.stone_dark, jitter);
                    let face = tint(b.stone_mid, jitter);
                    let mortar = tint(b.stone_edge, -8);

                    fill_rect(fb, x, y, TILE, TILE, mortar);
                    // Running-bond two-course stone brickwork
                    let off = if (tx + ty) % 2 == 0 { 0 } else { 4 };
                    fill_rect(fb, x + 1, y + 1, (7 + off).min(14), 6, face);
                    if 9 + off < 15 {
                        fill_rect(fb, x + 9 + off, y + 1, 15 - (9 + off), 6, base);
                    }
                    fill_rect(fb, x + 1, y + 8, 5, 7, base);
                    fill_rect(fb, x + 7, y + 8, 8, 7, face);
                    // Top-left bevel catchlight
                    fill_rect(fb, x + 1, y + 1, 6, 1, b.stone_hi);
                    fill_rect(fb, x + 7, y + 8, 6, 1, tint(b.stone_hi, -18));

                    // Occasional subtle weathering crack / brass rivet
                    if h % 7 == 0 {
                        put_px(fb, x + 4, y + 4, mortar);
                        put_px(fb, x + 5, y + 5, mortar);
                    }
                    if b.id == 2 && h % 3 == 0 {
                        put_px(fb, x + 2, y + 2, 0xFFE26A);
                        put_px(fb, x + 13, y + 13, 0xFFE26A);
                    }

                    // Neighbor-aware exposed edges!
                    let top_air = at(tx, ty - 1) == RoomTile::Air;
                    let bot_air = at(tx, ty + 1) == RoomTile::Air;
                    let left_air = at(tx - 1, ty) == RoomTile::Air;
                    let right_air = at(tx + 1, ty) == RoomTile::Air;

                    if top_air {
                        fill_rect(fb, x, y, TILE, 3, b.stone_hi);
                        fill_rect(fb, x, y, TILE, 1, tint(b.stone_hi, 36));
                        // Biome top-edge organic trim
                        if b.id == 1 && h % 2 == 0 {
                            fill_rect(fb, x + 1, y, 6, 3, 0x45B58B);
                            fill_rect(fb, x + 2, y + 3, 3, 2, 0x2F7D63);
                        } else if b.id == 3 && h % 4 == 0 {
                            fill_rect(fb, x + 3, y, 5, 1, 0xFF8838);
                        } else if b.id == 4 {
                            fill_rect(fb, x, y, TILE, 1, 0xFFF2A6);
                        }
                    }
                    if bot_air {
                        fill_rect(fb, x, y + TILE - 2, TILE, 2, b.stone_edge);
                        // Purely decorative ceiling overhang teeth / icicles / vines
                        if h % 5 == 0 && ty < 13 {
                            let len = 3 + (h % 4) as i32;
                            let dcol = match b.id {
                                1 => 0x5CC8C2,
                                3 => 0x4F2120,
                                4 => 0xE6C46A,
                                _ => b.stone_dark,
                            };
                            fill_rect(fb, x + 5, y + TILE, 3, len, dcol);
                            put_px(fb, x + 6, y + TILE + len, tint(dcol, 30));
                        }
                    }
                    if left_air {
                        fill_rect(fb, x, y, 2, TILE, b.stone_edge);
                    }
                    if right_air {
                        fill_rect(fb, x + TILE - 2, y, 2, TILE, b.stone_edge);
                    }
                }
                RoomTile::Platform => {
                    let is_exit_grate = down_open
                        && room.door_d
                        && ty == rh - 2
                        && tx >= room.door_d_col as i32
                        && tx <= room.door_d_col as i32 + 3;
                    if is_exit_grate {
                        let pulse = if (tick / 10) % 2 == 0 { 0x9DEFFF } else { 0x42C8E8 };
                        fill_rect(fb, x, y, TILE, 6, 0x162936);
                        fill_rect(fb, x + 2, y + 1, TILE - 4, 3, pulse);
                        fill_rect(fb, x + 4, y + 2, 2, 2, 0xFFFFFF);
                    } else {
                        // Ornate corbelled ledge with shadow underside & biome rivets
                        fill_rect(fb, x, y, TILE, 7, b.stone_edge);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, b.plat_top);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 1, tint(b.plat_top, 42));
                        fill_rect(fb, x + 1, y + 4, TILE - 2, 2, b.plat_bot);
                        if tx % 2 == 0 {
                            fill_rect(fb, x + 1, y + 7, 3, 3, b.stone_edge);
                            put_px(fb, x + 2, y + 7, b.plat_bot);
                        }
                    }
                }
                RoomTile::Spike => {
                    // Dark riveted iron plate + gleaming metallic spikes with crimson tips
                    fill_rect(fb, x, y + 14, TILE, 2, 0x1A111A);
                    for i in 0..2i32 {
                        let bx = x + i * 8;
                        for r in 0..7i32 {
                            let w = r + 1;
                            let ox = (7 - r) / 2;
                            fill_rect(fb, bx + ox, y + 7 + r, w, 1, if r < 2 { 0xFF5A5A } else { 0x8F9BB3 });
                            put_px(fb, bx + ox, y + 7 + r, if r < 2 { 0xFFF2A6 } else { 0xE6EEF8 });
                        }
                    }
                }
                RoomTile::Air => {}
            }
        }
    }
}

/// True radial atmospheric vignette framing every room like a lit cathedral diorama.
pub fn draw_vignette(fb: &mut [u32]) {
    draw_moody_vignette(fb, 0x05030B, 145);
}
