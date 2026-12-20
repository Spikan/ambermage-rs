//! Handcrafted procedural pixel art layer for Amber Mage:
//! - Parallax biome backdrops with animated storytelling props (stained glass, aqueducts
//!   & dripping water, meshing brass gears, molten lava channels, golden astrolabe)
//! - Neighbor-aware auto-tiled stone masonry with running-bond bricks, beveled edges,
//!   moss/vines/stalactites, rivets, corbelled ledges, and specular spikes
//! - Subtle edge vignette so torches, spells, and silhouettes pop with real depth.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};
use crate::gfx::{
    draw_godray, draw_line, draw_moody_vignette, fill_circle, fill_ellipse_alpha, radial_glow,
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

    // 1. Rich vertical sky/interior gradient tailored to Act 1's 5 atmospheric sub-zones
    for y in 0..SCREEN_H {
        let t = y as u32;
        let (r, g, bl) = match (kind, b.id) {
            (RoomKind::Boss, _) => (34 + t / 11, 13 + t / 22, 20 + t / 18),
            (_, 0) => (10 + t / 18, 17 + t / 13, 34 + t / 9),  // Frost Threshold (moonlit snow sky)
            (_, 1) => (14 + t / 18, 13 + t / 19, 27 + t / 13), // Ashen Belfry (gothic dusk nave)
            (_, 2) => (10 + t / 22, 13 + t / 20, 19 + t / 16), // Sunken Undercroft (damp soot crypt)
            (_, 3) => (28 + t / 11, 12 + t / 22, 15 + t / 20), // The First Kiln (furnace glow)
            _ => (11 + t / 16, 14 + t / 15, 36 + t / 9),       // High Spire Overlook (starry summit)
        };
        let col = (r.min(255) << 16) | (g.min(255) << 8) | bl.min(255);
        fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill(col);
    }

    // 2. Subtle far masonry courses (skipped on open-sky outdoor rooms 0 & 4!)
    if matches!(b.id, 1..=3) {
        let brick_col = match b.id {
            1 => 0x221E33,
            2 => 0x1A2029,
            _ => 0x2E161A,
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
    }

    // 3. Sub-zone parallax architecture & weather
    match b.id {
        0 => {
            // Frost Threshold: open twilight moon, distant snowy spire silhouettes & gently falling snow!
            let mx = 356 + par_far;
            radial_glow(fb, mx, 74 + sy_off, 64, 0x7CE3FF, 34);
            fill_circle(fb, mx, 74 + sy_off, 22, 0xE6F8FF);
            fill_circle(fb, mx - 6, 69 + sy_off, 4, 0xBDDDF0);
            for x in 0..SCREEN_W as i32 {
                let h = 176 + (((x + par_far) as f32 * 0.02).sin() * 16.0) as i32;
                fill_rect_alpha(fb, x, h + sy_off, 1, SCREEN_H as i32 - h, 0x162238, 195);
            }
            // Ruined gothic bridge buttresses
            for &px in &[96, 256, 416] {
                let x = px + par;
                fill_rect_alpha(fb, x - 14, 108 + sy_off, 28, 132, 0x141D2E, 180);
                fill_rect_alpha(fb, x - 16, 106 + sy_off, 32, 4, 0x7A96BD, 150);
            }
            // Gently drifting snowflakes!
            for s in 0..28u32 {
                let sx = ((s * 67 + 13 + (tick / 2)) % (SCREEN_W as u32)) as i32;
                let sy = ((s * 43 + tick) % (SCREEN_H as u32 - 24)) as i32 + 8;
                let sway = ((tick as f32 * 0.04 + s as f32).sin() * 4.0) as i32;
                put_px(fb, sx + sway, sy, if s % 3 == 0 { 0xFFFFFF } else { 0x9DEFFF });
            }
        }
        1 => {
            // The Ashen Belfry: tall gothic lancet windows, silent hanging bell silhouettes & pale ash shafts!
            for &wx in &[88, 240, 392] {
                let x = wx + par;
                radial_glow(fb, x, 92 + sy_off, 48, 0x526799, 28);
                fill_rect(fb, x - 18, 56 + sy_off, 36, 94, 0x0F0C1A);
                fill_circle(fb, x, 58 + sy_off, 16, 0x0F0C1A);
                fill_rect_alpha(fb, x - 14, 62 + sy_off, 28, 84, 0x32426E, 150);
                fill_circle(fb, x, 62 + sy_off, 13, 0x43588F);
                fill_rect(fb, x - 1, 48 + sy_off, 2, 100, 0x151124);
                fill_rect(fb, x - 14, 96 + sy_off, 28, 2, 0x151124);
                draw_godray(fb, x, 136 + sy_off, 22, 54, 126, 32, 0x9BB8E8, 22);
            }
            // Distant silent giant belfry bell silhouettes between windows
            for &bx in &[164, 316] {
                let x = bx + par_far;
                fill_rect_alpha(fb, x - 1, 24 + sy_off, 2, 34, 0x141021, 210);
                fill_circle(fb, x, 64 + sy_off, 11, 0x141021);
                fill_rect_alpha(fb, x - 14, 68 + sy_off, 28, 7, 0x141021, 220);
            }
        }
        2 => {
            // Sunken Undercroft: vaulted dark stone ribs, hanging iron chains & damp mist
            for &ax in &[72, 192, 312, 432] {
                let x = ax + par;
                fill_rect_alpha(fb, x - 22, 48 + sy_off, 12, 176, 0x0D1117, 185);
                fill_rect_alpha(fb, x + 10, 48 + sy_off, 12, 176, 0x0D1117, 185);
                fill_circle(fb, x, 54 + sy_off, 22, 0x11161F);
                let cx = x + 28;
                for link in (36..148).step_by(8) {
                    fill_rect(fb, cx, link + sy_off, 2, 5, if (link / 8) % 2 == 0 { 0x4A5363 } else { 0x262C36 });
                }
            }
            for m in 0..5i32 {
                let mx = ((m * 112 + (tick as i32 / 4)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, mx, 234 + sy_off, 66, 12, 0x1F2633, 56);
            }
        }
        3 => {
            // The First Kiln: colossal iron furnace grate glowing behind obsidian ribs & rising cinders!
            let kx = 240 + par_far;
            radial_glow(fb, kx, 168 + sy_off, 108, 0xFF5A1F, 48);
            fill_circle(fb, kx, 152 + sy_off, 46, 0x14080B);
            fill_rect_alpha(fb, kx - 46, 152 + sy_off, 92, 76, 0x14080B, 230);
            for gx in (kx - 36..=kx + 36).step_by(12) {
                fill_rect_alpha(fb, gx, 122 + sy_off, 5, 98, 0xFF6B2B, 95);
            }
            for &px in &[68, 152, 328, 412] {
                let x = px + par;
                fill_rect_alpha(fb, x - 12, 32 + sy_off, 24, 208, 0x17090C, 205);
            }
        }
        _ => {
            // High Spire Overlook: open starry night above cloud sea + towering distant Upper Keep!
            for s in 0..42u32 {
                let sx = ((s * 89 + 19) % (SCREEN_W as u32 - 12)) as i32 + 6;
                let sy = ((s * 47 + 7) % 146) as i32 + 6;
                put_px(fb, sx, sy, if (tick / 18 + s) % 5 == 0 { 0xFFFFFF } else { 0x8C9AD6 });
            }
            let sx = 286 + par_far;
            radial_glow(fb, sx, 92 + sy_off, 74, 0x7CE3FF, 30);
            fill_rect_alpha(fb, sx - 26, 54 + sy_off, 52, 168, 0x0E1021, 225);
            draw_line(fb, sx, 22 + sy_off, sx - 26, 54 + sy_off, 2, 0x0E1021);
            draw_line(fb, sx, 22 + sy_off, sx + 26, 54 + sy_off, 2, 0x0E1021);
            fill_rect(fb, sx - 3, 76 + sy_off, 6, 16, 0xFFB042);
            for c in 0..6i32 {
                let cx = ((c * 96 + (tick as i32 / 3)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, cx, 216 + sy_off, 72, 16, 0x293054, 72);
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
