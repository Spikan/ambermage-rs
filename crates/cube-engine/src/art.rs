//! `960×540` Illustrated Ink-Silhouette Gothic environment renderer (*Hollow Knight* / *Ender Lilies*):
//! - NO boxy 16×16 brick grids: deep velvety ink-void stone masses (`0x07070D`) with sculpted
//!   hand-inked rim contours, organic flagstone/snow/ash caps, vertical gothic pilasters & corbels!
//! - NO floating brown planks: wrought-iron & carved-stone gothic catwalk bridges with curved
//!   under-arch spandrels, rivets, and delicate chain hangers!
//! - Foreground `1.28x` parallax dark ink silhouettes (cathedral chains, arch pillars & drifting
//!   bokeh motes) passing *in front* of the playfield for genuine diorama depth.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};
use crate::gfx::{
    blend_color, draw_godray, draw_line, draw_ring, fill_circle, fill_circle_alpha,
    fill_ellipse_alpha, fill_triangle, radial_glow,
};
use crate::rooms::{Biome, RoomKind, RoomTile};
use crate::world::WorldRoom;

const HTILE: i32 = 32; // 16 world units * 2x high-res render scale = 32×32 px!
const VOID_INK: u32 = 0x07070D;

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

/// Draw a pointed gothic lancet arch silhouette centered at `(cx, top_y)` with width `2 * hw` and `h`.
fn draw_gothic_arch(fb: &mut [u32], cx: i32, top_y: i32, hw: i32, h: i32, col: u32, alpha: u32) {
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

/// Layered `960×540` painterly backdrop tailored to Act I's 5 atmospheric gothic zones.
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
    let par = -((cam_x * 0.32).round() as i32) + sx_off;
    let par_far = -((cam_x * 0.16).round() as i32) + sx_off;
    let par_y = -((cam_y * 0.22).round() as i32) + sy_off;

    // 1. Velvety painterly vertical gradient (smooth 540-line tonal ramp)
    for y in 0..SCREEN_H {
        let t = y as u32;
        let (r, g, bl) = match (kind, b.id) {
            (RoomKind::Boss, _) => (26 + t / 18, 10 + t / 44, 15 + t / 36),
            (_, 0) => (9 + t / 34, 16 + t / 24, 32 + t / 16),  // Frost Threshold
            (_, 1) => (12 + t / 36, 12 + t / 38, 24 + t / 24), // Ashen Belfry
            (_, 2) => (8 + t / 44, 11 + t / 38, 18 + t / 28),  // Sunken Undercroft
            (_, 3) => (24 + t / 20, 10 + t / 42, 13 + t / 38), // The First Kiln
            _ => (9 + t / 32, 13 + t / 28, 34 + t / 16),       // High Spire Overlook
        };
        let col = (r.min(255) << 16) | (g.min(255) << 8) | bl.min(255);
        fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill(col);
    }

    // 2. Distant soaring gothic cathedral ribs (soft silhouette depth — ZERO brick grids!)
    if matches!(b.id, 1..=3) {
        let rib_col = match b.id {
            1 => 0x181629,
            2 => 0x121822,
            _ => 0x211014,
        };
        for idx in -1..5i32 {
            let rx = idx * 240 + (par_far.rem_euclid(240));
            fill_rect_alpha(fb, rx - 14, 0, 28, SCREEN_H as i32, rib_col, 155);
            fill_rect_alpha(fb, rx - 16, 0, 2, SCREEN_H as i32, tint(rib_col, 16), 110);
            draw_gothic_arch(fb, rx + 120, 56 + (par_y / 3), 92, 420, 0x090811, 75);
        }
    }

    // 3. Zone-specific illustrated parallax architecture & atmospheric weather
    match b.id {
        0 => {
            // Frost Threshold: Luminous pale moon, jagged distant cathedral silhouettes & layered snowfall
            let mx = 710 + par_far;
            radial_glow(fb, mx, 144 + sy_off, 146, 0x7CE3FF, 42);
            radial_glow(fb, mx, 144 + sy_off, 78, 0xC8F6FF, 64);
            fill_circle(fb, mx, 144 + sy_off, 44, 0xECF9FF);
            fill_circle_alpha(fb, mx - 13, 134 + sy_off, 10, 0xB8DCEB, 160);
            fill_circle_alpha(fb, mx + 16, 156 + sy_off, 8, 0xB8DCEB, 140);

            // Distant gothic mountain & ruined spire horizon
            for x in 0..SCREEN_W as i32 {
                let xf = (x - par_far) as f32;
                let h = 342
                    + ((xf * 0.009).sin() * 34.0) as i32
                    + ((xf * 0.023).cos() * 14.0) as i32;
                fill_rect_alpha(fb, x, h + sy_off, 1, SCREEN_H as i32 - h, 0x111A2B, 215);
            }
            for &sx in &[210, 520, 830] {
                let x = sx + par;
                fill_triangle(fb, x - 30, 380 + sy_off, x + 30, 380 + sy_off, x, 198 + sy_off, 0x0C1321);
                fill_rect_alpha(fb, x - 22, 340 + sy_off, 44, 160, 0x0C1321, 220);
            }
            // Soft drifting snow flurries (multi-size depth!)
            for s in 0..52u32 {
                let sx = ((s * 137 + 29 + (tick / 2)) % (SCREEN_W as u32)) as i32;
                let sy = ((s * 83 + tick * (1 + s % 2)) % (SCREEN_H as u32 - 36)) as i32 + 12;
                let sway = ((tick as f32 * 0.035 + s as f32).sin() * 9.0) as i32;
                if s % 4 == 0 {
                    fill_circle_alpha(fb, sx + sway, sy, 2, 0xE6FAFF, 195);
                } else {
                    fill_rect(fb, sx + sway, sy, 2, 2, 0xA8ECFF);
                }
            }
        }
        1 => {
            // The Ashen Belfry: Tall pointed gothic lancet windows, lead tracery, huge silent bells & moonbeams!
            for &wx in &[176, 480, 784] {
                let x = wx + par;
                radial_glow(fb, x, 184 + sy_off, 118, 0x5B78B8, 36);
                draw_gothic_arch(fb, x, 92 + sy_off, 44, 214, 0x090812, 256);
                draw_gothic_arch(fb, x, 102 + sy_off, 36, 196, 0x2F426E, 175);
                draw_gothic_arch(fb, x, 110 + sy_off, 26, 180, 0x4C68A6, 125);
                // Delicate gothic stone tracery mullions + rose oculus
                fill_rect(fb, x - 2, 102 + sy_off, 4, 198, 0x0D0B17);
                fill_rect(fb, x - 36, 196 + sy_off, 72, 4, 0x0D0B17);
                draw_ring(fb, x, 146 + sy_off, 18, 3, 0x0D0B17, 240);
                draw_godray(fb, x, 248 + sy_off, 52, 132, 250, 68, 0x9EC0F2, 26);
            }
            // Colossal silent belfry bell silhouettes suspended high in the rafters
            for &bx in &[328, 632] {
                let x = bx + par_far;
                fill_rect_alpha(fb, x - 2, 24 + sy_off, 4, 78, 0x0E0B1A, 230);
                fill_circle(fb, x, 120 + sy_off, 24, 0x0E0B1A);
                fill_triangle(fb, x - 34, 148 + sy_off, x + 34, 148 + sy_off, x, 102 + sy_off, 0x0E0B1A);
                fill_circle(fb, x, 154 + sy_off, 6, 0x1A152E);
            }
        }
        2 => {
            // Sunken Undercroft: Vaulted crypt colonnades, iron chains & ground mist pools
            for &ax in &[144, 384, 624, 864] {
                let x = ax + par;
                draw_gothic_arch(fb, x, 84 + sy_off, 78, 380, 0x090D14, 195);
                let cx = x + 56;
                for link in (48..310).step_by(14) {
                    draw_ring(fb, cx, link + sy_off, 5, 2, 0x2F3847, 190);
                }
            }
            for m in 0..6i32 {
                let mx = ((m * 210 + (tick as i32 / 2)) % (SCREEN_W as i32 + 240)) - 120;
                fill_ellipse_alpha(fb, mx, 466 + sy_off, 140, 26, 0x222D3D, 58);
            }
        }
        3 => {
            // The First Kiln: Towering arched iron furnace grate pulsing behind obsidian ribs!
            let kx = 480 + par_far;
            let pulse = ((tick as f32 * 0.07).sin() * 12.0) as u32;
            radial_glow(fb, kx, 326 + sy_off, 240, 0xFF5A1F, 48 + pulse);
            draw_gothic_arch(fb, kx, 168 + sy_off, 112, 310, 0x110608, 245);
            for gx in (kx - 84..=kx + 84).step_by(24) {
                fill_rect_alpha(fb, gx, 214 + sy_off, 10, 240, 0xFF742E, 105);
            }
            for gy in (244..440).step_by(36) {
                fill_rect(fb, kx - 96, gy + sy_off, 192, 6, 0x17080B);
            }
        }
        _ => {
            // High Spire Overlook: Starlit velvet sky, cloud ocean & soaring distant Clockwork Keep!
            for s in 0..68u32 {
                let sx = ((s * 173 + 31) % (SCREEN_W as u32 - 24)) as i32 + 12;
                let sy = ((s * 97 + 17) % 292) as i32 + 12;
                let twinkle = (tick / 18 + s) % 6 == 0;
                if twinkle {
                    fill_circle(fb, sx, sy, 2, 0xFFFFFF);
                } else {
                    put_px(fb, sx, sy, 0x9BA8E0);
                }
            }
            let sx = 584 + par_far;
            radial_glow(fb, sx, 184 + sy_off, 160, 0x7CE3FF, 34);
            fill_rect_alpha(fb, sx - 52, 112 + sy_off, 104, 330, 0x0B0D1C, 235);
            fill_triangle(fb, sx - 58, 114 + sy_off, sx + 58, 114 + sy_off, sx, 38 + sy_off, 0x0B0D1C);
            draw_gothic_arch(fb, sx, 148 + sy_off, 10, 38, 0xFFB84D, 235);
            for c in 0..6i32 {
                let cx = ((c * 196 + (tick as i32 / 2)) % (SCREEN_W as i32 + 240)) - 120;
                fill_ellipse_alpha(fb, cx, 434 + sy_off, 148, 32, 0x262E54, 78);
            }
        }
    }
}

/// Render organic ink-silhouette terrain & wrought-iron arched gothic catwalks (`32×32` hi-res px per tile).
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
    let cam_xi = (cam_x * 2.0).round() as i32;
    let cam_yi = (cam_y * 2.0).round() as i32;
    let at = |tx: i32, ty: i32| -> RoomTile {
        if tx < 0 || ty < 0 || tx >= rw || ty >= rh {
            RoomTile::Solid
        } else {
            room.tiles[ty as usize * room.w + tx as usize]
        }
    };

    let tx0 = (cam_xi / HTILE - 1).max(0);
    let tx1 = ((cam_xi + SCREEN_W as i32) / HTILE + 1).min(rw - 1);
    let ty0 = (cam_yi / HTILE - 1).max(0);
    let ty1 = ((cam_yi + SCREEN_H as i32) / HTILE + 1).min(rh - 1);

    let rim_hi = tint(b.stone_hi, 24);
    let rim_mid = b.stone_mid;
    let rim_deep = tint(b.stone_dark, -18);

    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            let t = room.tiles[ty as usize * room.w + tx as usize];
            let x = tx * HTILE - cam_xi + sx_off;
            let y = ty * HTILE - cam_yi + sy_off;

            match t {
                RoomTile::Solid => {
                    // 1. Deep velvety ink interior (Hollow Knight silhouette style — NO brick grid!)
                    fill_rect(fb, x, y, HTILE, HTILE, VOID_INK);
                    let h = tile_hash(tx, ty, b.id as u32 + 17);

                    let top_air = at(tx, ty - 1) == RoomTile::Air;
                    let bot_air = at(tx, ty + 1) == RoomTile::Air;
                    let left_air = at(tx - 1, ty) == RoomTile::Air;
                    let right_air = at(tx + 1, ty) == RoomTile::Air;

                    // Subtle recessed carved gothic arch relief on buried wall margins only
                    if !top_air && !bot_air && !left_air && !right_air && h % 11 == 0 {
                        draw_ring(fb, x + 16, y + 16, 10, 1, tint(VOID_INK, 8), 140);
                    }

                    // 2. Sculpted organic stone floor rim (`top_air`)
                    if top_air {
                        for col in 0..HTILE {
                            let wx = tx * HTILE + col;
                            let wave = (((wx as f32 * 0.19).sin()
                                + (wx as f32 * 0.07).cos())
                                * 1.4)
                                .round() as i32;
                            let y_top = y + wave.clamp(0, 2);
                            // Soft 11px tonal gradient into VOID_INK
                            for d in 0..12i32 {
                                let c = if d == 0 {
                                    0x030308
                                } else if d <= 2 {
                                    rim_hi
                                } else if d <= 5 {
                                    rim_mid
                                } else {
                                    blend_color(rim_deep, VOID_INK, ((d - 5) as u32 * 256) / 7)
                                };
                                put_px(fb, x + col, y_top + d, c);
                            }
                            // Flagstone joint cleft every ~26px
                            if (wx + (ty * 13)) % 27 == 0 {
                                fill_rect(fb, x + col, y_top + 1, 2, 6, VOID_INK);
                            }
                        }
                        // Zone-authentic organic surface dressing (snow drift, pale ash, glowing ember seam)
                        if b.id == 0 || b.id == 4 {
                            fill_ellipse_alpha(fb, x + 16, y + 2, 15, 3, 0xE6F9FF, 210);
                        } else if b.id == 1 && h % 2 == 0 {
                            fill_ellipse_alpha(fb, x + 16, y + 2, 13, 2, 0xB8B0CC, 135);
                        } else if b.id == 3 && h % 3 == 0 {
                            fill_ellipse_alpha(fb, x + 16, y + 2, 11, 2, 0xFF7B29, 175);
                        }
                    }

                    // 3. Sculpted vertical gothic pilaster wall edges
                    if left_air {
                        for row in 0..HTILE {
                            let wy = ty * HTILE + row;
                            let wv = ((wy as f32 * 0.16).sin() * 1.1).round() as i32;
                            let x_edge = x + wv.clamp(0, 1);
                            put_px(fb, x_edge, y + row, 0x030308);
                            put_px(fb, x_edge + 1, y + row, rim_hi);
                            put_px(fb, x_edge + 2, y + row, rim_mid);
                            for d in 3..9 {
                                let c = blend_color(rim_deep, VOID_INK, ((d - 3) as u32 * 256) / 6);
                                put_px(fb, x_edge + d, y + row, c);
                            }
                        }
                    }
                    if right_air {
                        for row in 0..HTILE {
                            let wy = ty * HTILE + row;
                            let wv = ((wy as f32 * 0.16).cos() * 1.1).round() as i32;
                            let x_edge = x + HTILE - 1 - wv.clamp(0, 1);
                            put_px(fb, x_edge, y + row, 0x030308);
                            put_px(fb, x_edge - 1, y + row, tint(rim_hi, -14));
                            put_px(fb, x_edge - 2, y + row, rim_mid);
                            for d in 3..9 {
                                let c = blend_color(rim_deep, VOID_INK, ((d - 3) as u32 * 256) / 6);
                                put_px(fb, x_edge - d, y + row, c);
                            }
                        }
                    }

                    // 4. Sculpted ceiling vaulting & tapered icicles / gothic spires (`bot_air`)
                    if bot_air {
                        fill_rect(fb, x, y + HTILE - 6, HTILE, 4, rim_deep);
                        fill_rect(fb, x, y + HTILE - 2, HTILE, 2, 0x030308);
                        if h % 3 == 0 && ty < rh - 3 {
                            let spire_h = 8 + (h % 11) as i32;
                            let sx = x + 8 + (h % 16) as i32;
                            let scol = if b.id == 0 || b.id == 4 {
                                0x8ED8F8
                            } else {
                                tint(rim_deep, 10)
                            };
                            fill_triangle(
                                fb,
                                sx - 4,
                                y + HTILE - 2,
                                sx + 4,
                                y + HTILE - 2,
                                sx,
                                y + HTILE - 2 + spire_h,
                                scol,
                            );
                        }
                    }
                }
                RoomTile::Platform => {
                    let is_exit_grate = down_open
                        && room.door_d
                        && ty == rh - 2
                        && tx >= room.door_d_col as i32
                        && tx <= room.door_d_col as i32 + 3;
                    if is_exit_grate {
                        let pulse = if (tick / 10) % 2 == 0 {
                            0x9DEFFF
                        } else {
                            0x42C8E8
                        };
                        fill_rect(fb, x, y, HTILE, 10, 0x0B1520);
                        fill_rect(fb, x + 3, y + 2, HTILE - 6, 4, pulse);
                        fill_rect(fb, x + 8, y + 3, HTILE - 16, 2, 0xFFFFFF);
                    } else {
                        // Ornate Wrought-Iron & Carved-Stone Gothic Catwalk (NO floating brown planks!)
                        let left_plat = at(tx - 1, ty) == RoomTile::Platform;
                        let right_plat = at(tx + 1, ty) == RoomTile::Platform;
                        let left_wall = at(tx - 1, ty) == RoomTile::Solid;
                        let right_wall = at(tx + 1, ty) == RoomTile::Solid;

                        // Curved iron arch spandrel underneath platform!
                        for col in 0..HTILE {
                            let u = (col as f32 - 15.5).abs() / 15.5; // 0 center .. 1 ends
                            let arch_d = (4.0 + u * u * 11.0).round() as i32;
                            fill_rect_alpha(fb, x + col, y + 8, 1, arch_d, 0x090812, 235);
                            put_px(fb, x + col, y + 8 + arch_d, tint(b.stone_mid, -12));
                        }
                        // Delicate wrought-iron suspension chains on exposed span ends!
                        if !left_plat && !left_wall {
                            for cy in (y - 34..y).step_by(8) {
                                fill_rect_alpha(fb, x + 3, cy, 2, 5, 0x4A5068, 150);
                            }
                        }
                        if !right_plat && !right_wall {
                            for cy in (y - 34..y).step_by(8) {
                                fill_rect_alpha(fb, x + HTILE - 5, cy, 2, 5, 0x4A5068, 150);
                            }
                        }
                        // Carved stone deck slab + iron girder + silver rivets
                        fill_rect(fb, x, y, HTILE, 10, 0x05050B);
                        fill_rect(fb, x + 1, y + 1, HTILE - 2, 3, tint(b.stone_hi, 22));
                        fill_rect(fb, x + 1, y + 4, HTILE - 2, 4, 0x26283A);
                        put_px(fb, x + 6, y + 6, 0x9BA6C2);
                        put_px(fb, x + HTILE - 7, y + 6, 0x9BA6C2);
                    }
                }
                RoomTile::Spike => {
                    // Tall gothic wrought-iron lances rising from dark iron base
                    fill_rect(fb, x, y + 26, HTILE, 6, 0x0A0812);
                    for i in 0..3i32 {
                        let cx = x + 5 + i * 11;
                        fill_triangle(fb, cx - 5, y + 27, cx + 5, y + 27, cx, y + 8, 0x090812);
                        fill_triangle(fb, cx - 3, y + 27, cx + 3, y + 27, cx, y + 10, 0x7A849E);
                        draw_line(fb, cx - 2, y + 26, cx, y + 10, 1, 0xE6EEF8);
                    }
                }
                RoomTile::Air => {}
            }
        }
    }
}

/// Foreground `1.28x` parallax dark ink silhouettes passing *in front* of the camera!
pub fn draw_foreground_silhouettes(
    fb: &mut [u32],
    b: Biome,
    cam_x: f32,
    tick: u32,
) {
    let fg_par = -((cam_x * 2.56).round() as i32);

    // Out-of-focus foreground hanging cathedral chains / gothic ribs every 520px
    for k in -1..4i32 {
        let cx = (k * 520 + fg_par.rem_euclid(520)) - 40;
        if (-30..SCREEN_W as i32 + 30).contains(&cx) {
            for ly in (0..185).step_by(20) {
                draw_ring(fb, cx, ly, 7, 3, 0x04040A, 170);
            }
        }
    }

    // Soft foreground out-of-focus bokeh motes drifting across the lens
    for i in 0..7u32 {
        let bx = ((i * 211 + 57) as i32 + fg_par / 2).rem_euclid(SCREEN_W as i32 + 60) - 30;
        let by = SCREEN_H as i32 - 20 - (((tick * 2 + i * 79) % (SCREEN_H as u32 - 40)) as i32);
        let sway = ((tick as f32 * 0.03 + i as f32 * 1.9).sin() * 14.0) as i32;
        fill_circle_alpha(fb, bx + sway, by, 5 + (i % 3) as i32, b.mote_color, 34);
    }
}
