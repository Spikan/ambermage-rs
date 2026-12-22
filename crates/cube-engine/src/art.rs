//! Cohesive 16-bit/32-bit Moody Twilight Gothic pixel-art environments (`480×270`):
//! *Blasphemous* / *Castlevania: Symphony of the Night* slate-blue, plum stone, warm amber
//! lantern pools, lancet stained-glass windows, and hand-shaded running-bond pixel masonry.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};
use crate::gfx::{
    draw_godray, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha, fill_triangle,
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

/// Draw a pointed gothic lancet arch window silhouette on the pixel grid.
fn draw_lancet(fb: &mut [u32], cx: i32, top_y: i32, hw: i32, h: i32, col: u32, alpha: u32) {
    let arch_h = hw + hw / 2;
    for row in 0..h {
        let py = top_y + row;
        if !(0..SCREEN_H as i32).contains(&py) {
            continue;
        }
        let span = if row < arch_h {
            let t = row as f32 / arch_h.max(1) as f32;
            (hw as f32 * t.sqrt()).round() as i32
        } else {
            hw
        };
        if alpha >= 256 {
            fill_rect(fb, cx - span, py, span * 2, 1, col);
        } else {
            fill_rect_alpha(fb, cx - span, py, span * 2, 1, col, alpha);
        }
    }
}

/// Draw a swaying tattered gothic banner hanging from `top_y`.
fn draw_banner(fb: &mut [u32], cx: i32, top_y: i32, h: i32, col: u32, trim: u32, tick: u32, seed: u32) {
    fill_rect(fb, cx - 10, top_y - 2, 20, 3, 0x4A455C);
    fill_rect(fb, cx - 11, top_y - 3, 2, 5, 0x8F8466);
    fill_rect(fb, cx + 9, top_y - 3, 2, 5, 0x8F8466);
    for r in 0..h {
        let sway = (((tick as f32 * 0.035 + seed as f32 * 1.9 + r as f32 * 0.08).sin()) * (r as f32 / 34.0))
            .round() as i32;
        let hw = if r < h - 10 { 7 } else { ((h - r) * 7 / 10).max(1) };
        let py = top_y + r;
        fill_rect_alpha(fb, cx - hw + sway, py, hw * 2, 1, col, 210);
        if r < h - 10 {
            put_px(fb, cx - hw + sway, py, trim);
            put_px(fb, cx + hw - 1 + sway, py, trim);
        }
        if r == h / 3 || r == h / 3 + 1 {
            fill_rect_alpha(fb, cx - 3 + sway, py, 6, 1, trim, 175);
        }
    }
}

/// Draw a glowing circular rose window with leaded spokes.
fn draw_rose_window(fb: &mut [u32], cx: i32, cy: i32, r: i32, frame_c: u32, glass_c: u32, hi_c: u32) {
    radial_glow(fb, cx, cy, r + 32, glass_c, 48);
    fill_circle(fb, cx, cy, r + 3, frame_c);
    fill_circle_alpha(fb, cx, cy, r, glass_c, 195);
    fill_circle_alpha(fb, cx, cy, r - 6, hi_c, 140);
    // Leaded stone cross & diagonal spokes
    fill_rect(fb, cx - 1, cy - r, 2, r * 2, frame_c);
    fill_rect(fb, cx - r, cy - 1, r * 2, 2, frame_c);
    for d in -r + 4..=r - 4 {
        let p = (d as f32 * 0.707).round() as i32;
        put_px(fb, cx + p, cy + p, frame_c);
        put_px(fb, cx + p, cy - p, frame_c);
    }
    draw_ring(fb, cx, cy, r, 2, frame_c, 255);
    draw_ring(fb, cx, cy, r / 2, 2, frame_c, 235);
    fill_circle(fb, cx, cy, 4, hi_c);
}

/// Rich twilight gothic parallax backdrop for each of Act I's 5 zones (`480×270`).
#[allow(clippy::too_many_arguments)]
pub fn draw_biome_backdrop(
    fb: &mut [u32],
    room_id: usize,
    b: Biome,
    kind: RoomKind,
    tick: u32,
    cam_x: f32,
    cam_y: f32,
    sx_off: i32,
    sy_off: i32,
) {
    let par = -((cam_x * 0.18).round() as i32) + sx_off;
    let par_far = -((cam_x * 0.08).round() as i32) + sx_off;
    let par_y = -((cam_y * 0.12).round() as i32) + sy_off;

    // 1. Bold 16-bit banded twilight sky with ordered checkerboard dither transitions
    let sky_bands: &[u32] = match (kind, b.id) {
        (RoomKind::Boss, _) => &[0x260D1C, 0x361322, 0x4A1A26, 0x5E2429, 0x6E322C],
        (_, 0) => &[0x0B152C, 0x101E3B, 0x17294C, 0x20355E, 0x2C4570], // Frost Threshold
        (_, 1) => &[0x141026, 0x1D1635, 0x281D46, 0x342454, 0x432C5E], // Ashen Belfry (plum twilight)
        (_, 2) => &[0x0E141E, 0x141C29, 0x1A2535, 0x223042, 0x2B3B4E], // Sunken Undercroft
        (_, 3) => &[0x200E16, 0x2E121B, 0x3E1820, 0x502023, 0x622B24], // The First Kiln
        _ => &[0x0C132D, 0x121C3F, 0x192552, 0x223065, 0x2E3F76],      // High Spire Overlook
    };
    crate::gfx::draw_banded_dither_sky(fb, sky_bands, 10);

    // 2. Hand-shaded subtle background ashlar masonry courses (interior zones)
    if matches!(b.id, 1..=3) {
        let brick_hi = match b.id {
            1 => 0x2F2747,
            2 => 0x242D3B,
            _ => 0x3D1F26,
        };
        for row in 1..16i32 {
            let y = (row * 16 + par_y).rem_euclid(SCREEN_H as i32);
            fill_rect_alpha(fb, 0, y, SCREEN_W as i32, 1, 0x090712, 72);
            let x_shift = if row % 2 == 0 { 0 } else { 16 };
            for col_x in (0..SCREEN_W as i32 + 32).step_by(32) {
                let x = col_x + x_shift + (par_far % 32) - 16;
                fill_rect_alpha(fb, x, y, 1, 16, 0x090712, 65);
                let h = tile_hash(col_x / 32, row, b.id as u32 + 9);
                if h % 4 == 0 {
                    fill_rect_alpha(fb, x + 2, y + 2, 28, 12, brick_hi, 85);
                    fill_rect_alpha(fb, x + 2, y + 2, 28, 1, tint(brick_hi, 22), 70);
                }
            }
        }
    }

    // 3. Zone-specific 16-bit twilight gothic architecture
    match b.id {
        0 => {
            // Frost Threshold: glowing winter moon, layered snowy peaks & crumbling spires
            let mx = 354 + par_far;
            radial_glow(fb, mx, 72 + sy_off, 74, 0x7CE3FF, 42);
            fill_circle(fb, mx, 72 + sy_off, 23, 0xEAF8FF);
            fill_circle(fb, mx - 6, 67 + sy_off, 5, 0xC4DFED);
            fill_circle(fb, mx + 8, 79 + sy_off, 4, 0xC4DFED);
            // Layered twilight snowy mountain silhouettes (far haze + deep foreground ridge)
            for x in 0..SCREEN_W as i32 {
                let xf = (x - par_far) as f32;
                let h_far = 148 + ((xf * 0.015).sin() * 22.0) as i32 + ((xf * 0.037).cos() * 8.0) as i32;
                fill_rect(fb, x, h_far + sy_off, 1, SCREEN_H as i32 - h_far, 0x1A2540);
                let h_near = 178 + ((xf * 0.023 + 1.2).sin() * 14.0) as i32 + ((xf * 0.052).cos() * 5.0) as i32;
                fill_rect(fb, x, h_near + sy_off, 1, SCREEN_H as i32 - h_near, 0x0F1526);
                put_px(fb, x, h_near + sy_off, 0x3D567A);
            }
            for &bx in &[96, 256, 412] {
                let x = bx + par;
                fill_rect_alpha(fb, x - 14, 118 + sy_off, 28, 122, 0x12182B, 225);
                fill_rect_alpha(fb, x - 16, 116 + sy_off, 32, 3, 0x4E6A8F, 190);
            }
            for s in 0..32u32 {
                let sx = ((s * 67 + 13 + (tick / 2)) % (SCREEN_W as u32)) as i32;
                let sy = ((s * 43 + tick) % (SCREEN_H as u32 - 24)) as i32 + 8;
                let sway = ((tick as f32 * 0.04 + s as f32).sin() * 4.0) as i32;
                put_px(fb, sx + sway, sy, if s % 3 == 0 { 0xFFFFFF } else { 0xB8F0FF });
            }
        }
        1 => {
            // The Ashen Belfry: distinct per-room gothic interiors!
            if kind == RoomKind::Shop {
                // Cozy Candle Nook: warm timber alcove, apothecary shelves & draped cloth
                radial_glow(fb, 256 + par_far, 152 + sy_off, 145, 0xFF9F43, 40);
                // Timber wainscot backing behind merchant & pedestals
                for sx in (152..410).step_by(32) {
                    fill_rect_alpha(fb, sx + par, 128 + sy_off, 28, 112, 0x261A28, 220);
                    fill_rect_alpha(fb, sx + par, 128 + sy_off, 28, 2, 0x5C4050, 210);
                }
                // Apothecary wall shelves with tiny glowing vials
                for &(sh_y, seed) in &[(138, 1u32), (168, 2u32)] {
                    fill_rect(fb, 184 + par, sh_y + sy_off, 200, 3, 0x4A313D);
                    for i in 0..7i32 {
                        let bx = 196 + i * 26 + par;
                        let h = tile_hash(i, sh_y, seed);
                        let vcol = match h % 4 {
                            0 => 0x7CF3FF,
                            1 => 0xFFB042,
                            2 => 0xC47AFF,
                            _ => 0x72E89B,
                        };
                        fill_rect(fb, bx, sh_y - 8 + sy_off, 5, 8, 0x1A1320);
                        fill_rect_alpha(fb, bx + 1, sh_y - 5 + sy_off, 3, 4, vcol, 215);
                    }
                }
                draw_banner(fb, 108 + par, 78 + sy_off, 68, 0x5A2338, 0xC99E52, tick, 4);
            } else {
                // Alternate 3 unmistakable gothic silhouettes across Belfry rooms
                let variant = match room_id {
                    4 | 10 | 11 => 1, // Rose-window Sanctuary / Chapel / Overlook
                    5 | 8 | 9 | 23 => 2, // Tattered Banner Gallery / Shafts / Lift
                    _ => 0, // Classic Triple-Lancet Narthex
                };
                match variant {
                    1 => {
                        // Massive central rose window + narrow flanking lancets
                        draw_rose_window(fb, 240 + par, 92 + sy_off, 36, 0x151126, 0x3E5A99, 0x82B6F5);
                        draw_godray(fb, 240 + par, 128 + sy_off, 38, 86, 118, 44, 0xB8D4F8, 28);
                        for &wx in &[84, 396] {
                            let x = wx + par;
                            draw_lancet(fb, x, 64 + sy_off, 14, 86, 0x120F21, 256);
                            draw_lancet(fb, x, 69 + sy_off, 10, 78, 0x324675, 165);
                            fill_rect(fb, x - 1, 68 + sy_off, 2, 78, 0x151126);
                        }
                        draw_banner(fb, 148 + par_far, 42 + sy_off, 64, 0x3D234D, 0x8F7CA8, tick, room_id as u32);
                        draw_banner(fb, 332 + par_far, 42 + sy_off, 64, 0x3D234D, 0x8F7CA8, tick, room_id as u32 + 3);
                    }
                    2 => {
                        // Asymmetric twin tall lancets + hanging plum banners & iron chain trusses
                        for &wx in &[128, 352] {
                            let x = wx + par;
                            radial_glow(fb, x, 92 + sy_off, 58, 0x627AC2, 38);
                            draw_lancet(fb, x, 40 + sy_off, 24, 116, 0x120F21, 256);
                            draw_lancet(fb, x, 45 + sy_off, 20, 106, 0x3B4F82, 185);
                            draw_lancet(fb, x, 50 + sy_off, 15, 96, 0x5C7CC2, 130);
                            fill_rect(fb, x - 1, 45 + sy_off, 2, 108, 0x151126);
                            fill_rect(fb, x - 20, 96 + sy_off, 40, 2, 0x151126);
                            draw_ring(fb, x, 70 + sy_off, 10, 2, 0x151126, 240);
                            draw_godray(fb, x, 132 + sy_off, 24, 58, 126, 30, 0xA8C6F0, 22);
                        }
                        // Center hanging wrought-iron chain truss + bell/banner
                        let cx = 240 + par_far;
                        for link in (26..118).step_by(8) {
                            fill_rect(fb, cx - 1, link + sy_off, 2, 5, if (link / 8) % 2 == 0 { 0x4A4461 } else { 0x221C33 });
                        }
                        draw_banner(fb, 60 + par_far, 36 + sy_off, 78, 0x4A2236, 0xA88856, tick, room_id as u32 + 1);
                        draw_banner(fb, 420 + par_far, 36 + sy_off, 78, 0x4A2236, 0xA88856, tick, room_id as u32 + 5);
                    }
                    _ => {
                        // Classic Triple-Lancet Narthex with twin distant bells
                        for &wx in &[88, 240, 392] {
                            let x = wx + par;
                            radial_glow(fb, x, 92 + sy_off, 62, 0x627AC2, 42);
                            draw_lancet(fb, x, 46 + sy_off, 22, 108, 0x120F21, 256);
                            draw_lancet(fb, x, 51 + sy_off, 18, 99, 0x3B4F82, 185);
                            draw_lancet(fb, x, 56 + sy_off, 13, 90, 0x5C7CC2, 135);
                            fill_rect(fb, x - 1, 50 + sy_off, 2, 100, 0x151126);
                            fill_rect(fb, x - 18, 98 + sy_off, 36, 2, 0x151126);
                            draw_ring(fb, x, 73 + sy_off, 9, 2, 0x151126, 240);
                            draw_godray(fb, x, 130 + sy_off, 26, 62, 128, 34, 0xA8C6F0, 26);
                        }
                        for &bx in &[164, 316] {
                            let x = bx + par_far;
                            fill_rect_alpha(fb, x - 1, 24 + sy_off, 2, 34, 0x181326, 225);
                            fill_circle(fb, x, 66 + sy_off, 12, 0x181326);
                            fill_rect_alpha(fb, x - 15, 70 + sy_off, 30, 8, 0x181326, 230);
                        }
                    }
                }
            }
        }
        2 => {
            // Sunken Undercroft: alternating vaulted aqueduct piers & iron-chain cage rooms
            let cage_style = room_id % 2 == 1;
            for &ax in &[72, 192, 312, 432] {
                let x = ax + par;
                fill_rect_alpha(fb, x - 22, 44 + sy_off, 12, 180, 0x131924, 195);
                fill_rect_alpha(fb, x + 10, 44 + sy_off, 12, 180, 0x131924, 195);
                draw_lancet(fb, x, 46 + sy_off, 18, 120, 0x0E131C, 160);
                if cage_style {
                    let cx = x + 28;
                    for link in (34..136).step_by(8) {
                        fill_rect(fb, cx, link + sy_off, 2, 5, if (link / 8) % 2 == 0 { 0x5A667A } else { 0x2B3340 });
                    }
                    // Hanging iron lantern-cage silhouette
                    fill_rect_alpha(fb, cx - 5, 136 + sy_off, 12, 2, 0x2A3240, 220);
                    fill_rect_alpha(fb, cx - 4, 138 + sy_off, 2, 14, 0x2A3240, 200);
                    fill_rect_alpha(fb, cx + 4, 138 + sy_off, 2, 14, 0x2A3240, 200);
                    fill_rect_alpha(fb, cx - 5, 152 + sy_off, 12, 2, 0x2A3240, 220);
                } else {
                    // Subtle weeping damp aqueduct streak inside arch
                    let sx = x + ((room_id as i32 * 5) % 9) - 4;
                    fill_rect_alpha(fb, sx, 68 + sy_off, 2, 130, 0x3D5670, 52);
                }
            }
            for m in 0..5i32 {
                let mx = ((m * 112 + (tick as i32 / 4)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, mx, 234 + sy_off, 68, 12, 0x2A3647, 68);
            }
        }
        3 => {
            // The First Kiln: glowing arched furnace grate clipped inside the lancet curve, ember bed & chains
            let kx = 240 + par_far;
            let pulse = ((tick as f32 * 0.08).sin() * 12.0) as u32;
            radial_glow(fb, kx, 168 + sy_off, 128, 0xFF5A1F, 56 + pulse);
            draw_lancet(fb, kx, 84 + sy_off, 58, 152, 0x0F0709, 250);
            draw_lancet(fb, kx, 88 + sy_off, 53, 146, 0x2B0C0E, 240);
            // Inner glowing firebox clipped cleanly to the lancet span
            let arch_h = 52 + 26;
            for row in 0..144i32 {
                let py = 90 + row + sy_off;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let span = if row < arch_h {
                    let t = row as f32 / arch_h as f32;
                    (50.0 * t.sqrt()).round() as i32
                } else {
                    50
                };
                // Glowing ember core brighter near bottom
                let ember_col = if row > 112 { 0xFF8C3B } else if row > 72 { 0xFF6024 } else { 0xB83218 };
                let alpha = 44 + (row as u32 / 3).min(56);
                fill_rect_alpha(fb, kx - span, py, span * 2, 1, ember_col, alpha);
                // Vertical wrought-iron grate bars strictly inside arch curve
                for gx in (kx - 36..=kx + 36).step_by(12) {
                    if gx >= kx - span + 2 && gx <= kx + span - 5 {
                        fill_rect(fb, gx, py, 3, 1, 0x1A0B0F);
                        put_px(fb, gx + 3, py, 0x4A1D1B);
                    }
                }
                // Horizontal iron crossbars clipped cleanly inside the arch span
                if row == 42 || row == 60 || row == 78 || row == 96 || row == 114 || row == 132 {
                    fill_rect(fb, kx - span, py, span * 2, 3, 0x16090C);
                }
            }
            // Glowing slag/ember bed at bottom of grate
            fill_rect_alpha(fb, kx - 48, 224 + sy_off, 96, 8, 0xFF9E44, 105 + pulse);
            // Flanking heavy hanging furnace chains
            for &cx_off in &[-82, 82] {
                let cx = kx + cx_off;
                for link in (30..168).step_by(8) {
                    fill_rect(fb, cx - 1, link + sy_off, 3, 5, if (link / 8) % 2 == 0 { 0x4E3336 } else { 0x241317 });
                }
            }
        }
        _ => {
            // High Spire Overlook: starlit velvet sky, cloud bank & distant Clockwork Keep
            for s in 0..48u32 {
                let sx = ((s * 89 + 19) % (SCREEN_W as u32 - 12)) as i32 + 6;
                let sy = ((s * 47 + 7) % 146) as i32 + 6;
                put_px(fb, sx, sy, if (tick / 18 + s) % 5 == 0 { 0xFFFFFF } else { 0x9EADE6 });
            }
            let sx = 286 + par_far;
            radial_glow(fb, sx, 92 + sy_off, 78, 0x7CE3FF, 34);
            fill_rect_alpha(fb, sx - 26, 54 + sy_off, 52, 168, 0x14172E, 230);
            fill_triangle(fb, sx - 28, 54 + sy_off, sx + 28, 54 + sy_off, sx, 20 + sy_off, 0x14172E);
            fill_rect(fb, sx - 3, 76 + sy_off, 6, 16, 0xFFB84D);
            for c in 0..6i32 {
                let cx = ((c * 96 + (tick as i32 / 3)) % (SCREEN_W as i32 + 120)) - 60;
                fill_ellipse_alpha(fb, cx, 216 + sy_off, 74, 16, 0x323A66, 82);
            }
        }
    }
}

/// Hand-shaded running-bond pixel masonry tiles (`16×16`) with rich twilight bevels & zone trim.
#[allow(clippy::too_many_arguments)]
pub fn draw_room_tiles(
    fb: &mut [u32],
    room: &WorldRoom,
    b: Biome,
    cam_x: f32,
    cam_y: f32,
    sx_off: i32,
    sy_off: i32,
    down_open: bool,
    tick: u32,
) {
    let rw = room.w as i32;
    let rh = room.h as i32;
    let cam_xi = cam_x.round() as i32;
    let cam_yi = cam_y.round() as i32;
    let at = |tx: i32, ty: i32| -> RoomTile {
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh {
            RoomTile::Solid
        } else {
            room.tiles[ty as usize * room.w + tx as usize]
        }
    };

    let tx0 = (cam_xi / TILE - 1).max(0);
    let tx1 = ((cam_xi + SCREEN_W as i32) / TILE + 1).min(rw - 1);
    let ty0 = (cam_yi / TILE - 1).max(0);
    let ty1 = ((cam_yi + SCREEN_H as i32) / TILE + 1).min(rh - 1);

    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            let t = room.tiles[ty as usize * room.w + tx as usize];
            let x = tx * TILE - cam_xi + sx_off;
            let y = ty * TILE - cam_yi + sy_off;
            match t {
                RoomTile::Solid => {
                    let h = tile_hash(tx, ty, b.id as u32 + 13);
                    let jitter = ((h % 9) as i32) - 4;
                    let base = tint(b.stone_dark, jitter - 4);
                    let face = tint(b.stone_mid, jitter - 6);
                    let mortar = tint(b.stone_edge, -12);

                    fill_rect(fb, x, y, TILE, TILE, mortar);
                    let off = if (tx + ty) % 2 == 0 { 0 } else { 4 };
                    fill_rect(fb, x + 1, y + 1, (7 + off).min(14), 6, face);
                    if 9 + off < 15 {
                        fill_rect(fb, x + 9 + off, y + 1, 15 - (9 + off), 6, base);
                    }
                    fill_rect(fb, x + 1, y + 8, 5, 7, base);
                    fill_rect(fb, x + 7, y + 8, 8, 7, face);
                    fill_rect(fb, x + 1, y + 1, 6, 1, tint(b.stone_hi, -28));
                    fill_rect(fb, x + 7, y + 8, 6, 1, tint(b.stone_hi, -38));
                    if h % 7 == 0 {
                        put_px(fb, x + 4, y + 4, mortar);
                        put_px(fb, x + 5, y + 5, mortar);
                    }

                    let top_air = at(tx, ty - 1) == RoomTile::Air;
                    let bot_air = at(tx, ty + 1) == RoomTile::Air;
                    let left_air = at(tx - 1, ty) == RoomTile::Air;
                    let right_air = at(tx + 1, ty) == RoomTile::Air;

                    if top_air {
                        fill_rect(fb, x, y, TILE, 3, b.stone_hi);
                        fill_rect(fb, x, y, TILE, 1, tint(b.stone_hi, 34));
                        if b.id == 0 || b.id == 4 {
                            fill_rect(fb, x, y, TILE, 2, 0xE6F8FF);
                            if h % 2 == 0 {
                                fill_rect(fb, x + 2, y + 2, 6, 1, 0xB8DDF0);
                            }
                        } else if b.id == 1 && h % 2 == 0 {
                            fill_rect(fb, x + 1, y, 6, 2, 0x4E8778);
                            put_px(fb, x + 2, y + 2, 0x355E54);
                        } else if b.id == 3 && h % 4 == 0 {
                            fill_rect(fb, x + 3, y, 5, 1, 0xFF8838);
                        }
                    }
                    if bot_air {
                        fill_rect(fb, x, y + TILE - 2, TILE, 2, b.stone_edge);
                        if h % 5 == 0 && ty < rh - 3 {
                            let len = 3 + (h % 4) as i32;
                            let dcol = match b.id {
                                0 | 4 => 0x8ED8F8,
                                1 => 0x4E6480,
                                3 => 0x5C2524,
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
                        && ty == rh - 2
                        && room.doors.iter().any(|d| {
                            d.side == crate::world::DoorSide::Down
                                && tx >= d.pos as i32
                                && tx <= d.pos as i32 + 3
                        });
                    if is_exit_grate {
                        let pulse = if (tick / 10) % 2 == 0 { 0x9DEFFF } else { 0x42C8E8 };
                        fill_rect(fb, x, y, TILE, 6, 0x162936);
                        fill_rect(fb, x + 2, y + 1, TILE - 4, 3, pulse);
                        fill_rect(fb, x + 4, y + 2, 2, 2, 0xFFFFFF);
                    } else {
                        let left_plat = at(tx - 1, ty) == RoomTile::Platform;
                        let right_plat = at(tx + 1, ty) == RoomTile::Platform;
                        let left_solid = at(tx - 1, ty) == RoomTile::Solid;
                        let right_solid = at(tx + 1, ty) == RoomTile::Solid;
                        fill_rect(fb, x, y, TILE, 7, b.stone_edge);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 3, b.plat_top);
                        fill_rect(fb, x + 1, y + 1, TILE - 2, 1, tint(b.plat_top, 38));
                        fill_rect(fb, x + 1, y + 4, TILE - 2, 2, b.plat_bot);
                        // Iron corner rivets on outer end-caps so beams feel bolted & handcrafted
                        if !left_plat {
                            fill_rect(fb, x, y, 2, 8, tint(b.stone_edge, 14));
                            put_px(fb, x + 1, y + 2, 0xB8C0D0);
                            if !left_solid {
                                // Subtle diagonal knee-brace underneath left end
                                fill_rect(fb, x + 3, y + 7, 3, 2, b.stone_edge);
                                fill_rect(fb, x + 2, y + 9, 2, 2, b.stone_edge);
                            }
                        }
                        if !right_plat {
                            fill_rect(fb, x + TILE - 2, y, 2, 8, tint(b.stone_edge, 14));
                            put_px(fb, x + TILE - 2, y + 2, 0xB8C0D0);
                            if !right_solid {
                                // Subtle diagonal knee-brace underneath right end
                                fill_rect(fb, x + TILE - 6, y + 7, 3, 2, b.stone_edge);
                                fill_rect(fb, x + TILE - 4, y + 9, 2, 2, b.stone_edge);
                            }
                        }
                        if left_plat && right_plat && tx % 2 == 0 {
                            // Subtle vertical plank join / iron bolt along span
                            fill_rect(fb, x + 7, y + 1, 1, 5, b.stone_edge);
                            put_px(fb, x + 2, y + 2, tint(b.plat_top, 52));
                        }
                        // Faint upward iron suspension chains on Undercroft & Kiln platforms
                        if (b.id == 2 || b.id == 3) && (!left_plat || !right_plat) && ty > 3 {
                            let cx = if !left_plat { x + 4 } else { x + TILE - 5 };
                            for cy in (2 * TILE..y).step_by(6) {
                                fill_rect_alpha(fb, cx, cy, 1, 3, 0x7A8499, 78);
                            }
                        }
                    }
                }
                RoomTile::Spike => {
                    fill_rect(fb, x, y + 14, TILE, 2, 0x1A111A);
                    for i in 0..2i32 {
                        let bx = x + i * 8;
                        for r in 0..7i32 {
                            let w = r + 1;
                            let ox = (7 - r) / 2;
                            fill_rect(fb, bx + ox, y + 7 + r, w, 1, if r < 2 { 0xFF6B6B } else { 0x8F9BB3 });
                            put_px(fb, bx + ox, y + 7 + r, if r < 2 { 0xFFF2A6 } else { 0xE6EEF8 });
                        }
                    }
                }
                RoomTile::PrismSlash | RoomTile::PrismBackslash => {
                    let slash = t == RoomTile::PrismSlash;
                    let cx = x + TILE / 2;
                    let cy = y + TILE / 2;
                    let pulse = ((tick / 12) % 2) as i32;
                    radial_glow(fb, cx, cy, 13 + pulse, 0x7CF3FF, 42);
                    // Crystalline 45-degree beveled wedge
                    if slash {
                        fill_triangle(fb, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y, 0x162C42);
                        fill_triangle(fb, x + 2, y + TILE - 2, x + TILE - 2, y + TILE - 2, x + TILE - 2, y + 2, 0x3D9AD1);
                        for k in 0..TILE - 1 {
                            put_px(fb, x + k, y + TILE - 1 - k, 0xE8FCFF);
                            if k + 1 < TILE {
                                put_px(fb, x + k + 1, y + TILE - 1 - k, 0x9DEFFF);
                            }
                        }
                    } else {
                        fill_triangle(fb, x, y, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, 0x162C42);
                        fill_triangle(fb, x + 1, y + 2, x + 1, y + TILE - 2, x + TILE - 3, y + TILE - 2, 0x3D9AD1);
                        for k in 0..TILE - 1 {
                            put_px(fb, x + k, y + k, 0xE8FCFF);
                            if k > 0 {
                                put_px(fb, x + k - 1, y + k, 0x9DEFFF);
                            }
                        }
                    }
                }
                RoomTile::KickerRight | RoomTile::KickerLeft => {
                    let right = t == RoomTile::KickerRight;
                    let hi = if (tick / 10) % 2 == 0 { 0xFFF2A6 } else { 0xFFB042 };
                    radial_glow(fb, x + TILE / 2, y + TILE / 2, 13, 0xFFB042, 30);
                    // Full 16x16 timber trestle ramp + warm brass-capped ski lip (flush with stone blocks!)
                    if right {
                        fill_triangle(fb, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y, 0x3D2618);
                        fill_triangle(fb, x + 2, y + TILE - 2, x + TILE - 2, y + TILE - 2, x + TILE - 2, y + 2, 0x7A4B2A);
                        // Timber support struts
                        fill_rect(fb, x + TILE - 3, y + 2, 2, TILE - 2, 0x24150D);
                        fill_rect(fb, x + TILE / 2 + 1, y + 8, 2, TILE - 8, 0x4A2E1A);
                        for k in 0..TILE {
                            let ry = y + TILE - 1 - k;
                            put_px(fb, x + k, ry, hi);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, 0xFFD23F);
                            }
                        }
                        // Animated upward-right boost arrow chevron floating just above the ramp
                        let ax = x + 3;
                        let ay = y + 2 - ((tick / 12) % 2) as i32;
                        put_px(fb, ax, ay, hi);
                        put_px(fb, ax + 1, ay, hi);
                        put_px(fb, ax + 2, ay, hi);
                        put_px(fb, ax + 2, ay + 1, hi);
                        put_px(fb, ax + 2, ay + 2, hi);
                    } else {
                        fill_triangle(fb, x, y, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, 0x3D2618);
                        fill_triangle(fb, x + 1, y + 2, x + 1, y + TILE - 2, x + TILE - 3, y + TILE - 2, 0x7A4B2A);
                        fill_rect(fb, x + 1, y + 2, 2, TILE - 2, 0x24150D);
                        fill_rect(fb, x + TILE / 2 - 3, y + 8, 2, TILE - 8, 0x4A2E1A);
                        for k in 0..TILE {
                            let ry = y + k;
                            put_px(fb, x + k, ry, hi);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, 0xFFD23F);
                            }
                        }
                        let ax = x + 10;
                        let ay = y + 2 - ((tick / 12) % 2) as i32;
                        put_px(fb, ax, ay, hi);
                        put_px(fb, ax + 1, ay, hi);
                        put_px(fb, ax + 2, ay, hi);
                        put_px(fb, ax, ay + 1, hi);
                        put_px(fb, ax, ay + 2, hi);
                    }
                }
                RoomTile::SlopeUpRight | RoomTile::SlopeUpLeft => {
                    let up_right = t == RoomTile::SlopeUpRight;
                    if up_right {
                        fill_triangle(fb, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y, b.stone_edge);
                        fill_triangle(fb, x + 1, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y + 1, b.stone_mid);
                        fill_triangle(fb, x + 4, y + TILE - 1, x + TILE - 1, y + TILE - 1, x + TILE - 1, y + 4, b.stone_dark);
                        for k in 0..TILE {
                            let ry = y + TILE - 1 - k;
                            put_px(fb, x + k, ry, 0xD8F4FF);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, b.stone_hi);
                            }
                            if ry + 2 < y + TILE {
                                put_px(fb, x + k, ry + 2, 0x5CEBFF);
                            }
                        }
                    } else {
                        fill_triangle(fb, x, y, x, y + TILE - 1, x + TILE - 1, y + TILE - 1, b.stone_edge);
                        fill_triangle(fb, x, y + 1, x, y + TILE - 1, x + TILE - 2, y + TILE - 1, b.stone_mid);
                        fill_triangle(fb, x, y + 4, x, y + TILE - 1, x + TILE - 5, y + TILE - 1, b.stone_dark);
                        for k in 0..TILE {
                            let ry = y + k;
                            put_px(fb, x + k, ry, 0xD8F4FF);
                            if ry + 1 < y + TILE {
                                put_px(fb, x + k, ry + 1, b.stone_hi);
                            }
                            if ry + 2 < y + TILE {
                                put_px(fb, x + k, ry + 2, 0x5CEBFF);
                            }
                        }
                    }
                }
                RoomTile::Air => {}
            }
        }
    }
}

/// Subtle drifting foreground twilight mist motes.
pub fn draw_foreground_silhouettes(fb: &mut [u32], b: Biome, cam_x: f32, tick: u32) {
    let fg_par = -((cam_x * 1.25).round() as i32);
    for i in 0..6u32 {
        let bx = ((i * 97 + 23) as i32 + fg_par / 2).rem_euclid(SCREEN_W as i32 + 30) - 15;
        let by = SCREEN_H as i32 - 14 - (((tick + i * 41) % (SCREEN_H as u32 - 28)) as i32);
        let sway = ((tick as f32 * 0.04 + i as f32 * 1.7).sin() * 6.0) as i32;
        fill_circle_alpha(fb, bx + sway, by, 2 + (i % 2) as i32, b.mote_color, 36);
    }
}
