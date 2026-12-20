//! Atmospheric pixel-art raster primitives for Amber Mage:
//! true circles, ellipses, rings, lines, additive stepped radial glows,
//! diagonal volumetric beams, sweeping crescent weapon arcs, and indexed
//! pixel-art sprite blitting with chromatic outlines & horizontal flip.

use crate::font::{put_px, SCREEN_H, SCREEN_W};

#[inline]
pub fn blend_color(bg: u32, fg: u32, alpha: u32) -> u32 {
    let a = alpha.min(256);
    let inv = 256 - a;
    let r = (((bg >> 16) & 0xFF) * inv + ((fg >> 16) & 0xFF) * a) >> 8;
    let g = (((bg >> 8) & 0xFF) * inv + ((fg >> 8) & 0xFF) * a) >> 8;
    let b = ((bg & 0xFF) * inv + (fg & 0xFF) * a) >> 8;
    (r << 16) | (g << 8) | b
}

#[inline]
pub fn add_color(bg: u32, fg: u32, strength: u32) -> u32 {
    let s = strength.min(256);
    let r = (((bg >> 16) & 0xFF) + ((((fg >> 16) & 0xFF) * s) >> 8)).min(255);
    let g = (((bg >> 8) & 0xFF) + ((((fg >> 8) & 0xFF) * s) >> 8)).min(255);
    let b = ((bg & 0xFF) + (((fg & 0xFF) * s) >> 8)).min(255);
    (r << 16) | (g << 8) | b
}

#[inline]
pub fn put_px_alpha(fb: &mut [u32], x: i32, y: i32, color: u32, alpha: u32) {
    if alpha == 0 || x < 0 || y < 0 || (x as usize) >= SCREEN_W || (y as usize) >= SCREEN_H {
        return;
    }
    let idx = (y as usize) * SCREEN_W + (x as usize);
    fb[idx] = blend_color(fb[idx], color, alpha);
}

#[inline]
pub fn put_px_add(fb: &mut [u32], x: i32, y: i32, color: u32, strength: u32) {
    if strength == 0 || x < 0 || y < 0 || (x as usize) >= SCREEN_W || (y as usize) >= SCREEN_H {
        return;
    }
    let idx = (y as usize) * SCREEN_W + (x as usize);
    fb[idx] = add_color(fb[idx], color, strength);
}

/// Filled integer circle (true rounded silhouettes!).
pub fn fill_circle(fb: &mut [u32], cx: i32, cy: i32, r: i32, color: u32) {
    if r <= 0 {
        put_px(fb, cx, cy, color);
        return;
    }
    let r2 = r * r;
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let x0 = (cx - r).max(0);
        let x1 = (cx + r).min(SCREEN_W as i32 - 1);
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            if dx * dx + dy * dy <= r2 {
                fb[row + (x as usize)] = color;
            }
        }
    }
}

/// Alpha-blended circle for shadows, smoke puffs, and soft shapes.
pub fn fill_circle_alpha(fb: &mut [u32], cx: i32, cy: i32, r: i32, color: u32, alpha: u32) {
    if r <= 0 {
        put_px_alpha(fb, cx, cy, color, alpha);
        return;
    }
    let r2 = r * r;
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let x0 = (cx - r).max(0);
        let x1 = (cx + r).min(SCREEN_W as i32 - 1);
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            if dx * dx + dy * dy <= r2 {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

/// Alpha-blended filled ellipse — great for ground contact shadows & organic blobs.
pub fn fill_ellipse_alpha(fb: &mut [u32], cx: i32, cy: i32, rx: i32, ry: i32, color: u32, alpha: u32) {
    if rx <= 0 || ry <= 0 {
        return;
    }
    let rx2 = (rx * rx) as f32;
    let ry2 = (ry * ry) as f32;
    let y0 = (cy - ry).max(0);
    let y1 = (cy + ry).min(SCREEN_H as i32 - 1);
    for y in y0..=y1 {
        let dy = (y - cy) as f32;
        let ny = (dy * dy) / ry2;
        let x0 = (cx - rx).max(0);
        let x1 = (cx + rx).min(SCREEN_W as i32 - 1);
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = (x - cx) as f32;
            if (dx * dx) / rx2 + ny <= 1.0 {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

/// Crisp circular shockwave ring.
pub fn draw_ring(fb: &mut [u32], cx: i32, cy: i32, r: i32, thickness: i32, color: u32, alpha: u32) {
    if r <= 0 || alpha == 0 {
        return;
    }
    let outer = r * r;
    let inner = (r - thickness).max(0) * (r - thickness).max(0);
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let x0 = (cx - r).max(0);
        let x1 = (cx + r).min(SCREEN_W as i32 - 1);
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            let d2 = dx * dx + dy * dy;
            if d2 <= outer && d2 >= inner {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

/// Smooth velvety additive radial lantern glow (no harsh target rings!).
pub fn radial_glow(fb: &mut [u32], cx: i32, cy: i32, radius: i32, color: u32, max_strength: u32) {
    if radius <= 1 || max_strength == 0 {
        return;
    }
    let r2 = (radius * radius) as f32;
    let y0 = (cy - radius).max(0);
    let y1 = (cy + radius).min(SCREEN_H as i32 - 1);
    let x0 = (cx - radius).max(0);
    let x1 = (cx + radius).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = (y - cy) as f32;
        let dy2 = dy * dy;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = (x - cx) as f32;
            let d2 = dx * dx + dy2;
            if d2 >= r2 {
                continue;
            }
            let t = 1.0 - (d2.sqrt() / radius as f32);
            // Smooth cubic-quadratic falloff for genuine moody lantern light
            let s = (t * t * max_strength as f32) as u32;
            if s > 1 {
                fb[row + (x as usize)] = add_color(fb[row + (x as usize)], color, s);
            }
        }
    }
}

/// Soft diagonal volumetric light shaft (god-ray / moonlight beam).
#[allow(clippy::too_many_arguments)]
pub fn draw_godray(
    fb: &mut [u32],
    top_x: i32,
    top_y: i32,
    top_w: i32,
    bot_w: i32,
    height: i32,
    slant: i32,
    color: u32,
    max_alpha: u32,
) {
    if height <= 0 || max_alpha == 0 {
        return;
    }
    for row in 0..height {
        let y = top_y + row;
        if y < 0 || (y as usize) >= SCREEN_H {
            continue;
        }
        let t = row as f32 / height as f32;
        let cx = top_x as f32 + slant as f32 * t;
        let w = top_w as f32 + (bot_w - top_w) as f32 * t;
        let x0 = (cx - w * 0.5).floor() as i32;
        let x1 = (cx + w * 0.5).ceil() as i32;
        let vfade = (1.0 - t * 0.85).max(0.0);
        let row_idx = (y as usize) * SCREEN_W;
        for x in x0.max(0)..=x1.min(SCREEN_W as i32 - 1) {
            let edge = 1.0 - (((x as f32 - cx).abs()) / (w * 0.5).max(1.0)).min(1.0);
            let a = (vfade * edge * max_alpha as f32) as u32;
            if a > 1 {
                fb[row_idx + (x as usize)] = add_color(fb[row_idx + (x as usize)], color, a);
            }
        }
    }
}

/// Bresenham integer line with optional thickness (great for staff shafts, chains, lightning!).
pub fn draw_line(fb: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32, thickness: i32, color: u32) {
    let mut x = x0;
    let mut y = y0;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let r = (thickness - 1).max(0);
    loop {
        if r == 0 {
            put_px(fb, x, y, color);
        } else {
            fill_circle(fb, x, y, r, color);
        }
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Soft additive lightning line with glow halo.
pub fn draw_glow_line(fb: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32, core: u32, glow: u32) {
    let mut x = x0;
    let mut y = y0;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_px_add(fb, x - 1, y, glow, 110);
        put_px_add(fb, x + 1, y, glow, 110);
        put_px_add(fb, x, y - 1, glow, 110);
        put_px_add(fb, x, y + 1, glow, 110);
        put_px(fb, x, y, core);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Draw a true sweeping Hollow Knight-style tapered crescent slash arc!
/// Shows a bold, wide ~145° curved blade immediately on frame 1 that thins & fades smoothly.
#[allow(clippy::too_many_arguments)]
pub fn draw_crescent_slash(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    radius: f32,
    max_width: f32,
    base_angle: f32,
    sweep: f32,
    progress: f32,
    outer_col: u32,
    mid_col: u32,
    core_col: u32,
) {
    let fade = (1.0 - progress * progress * 0.92).clamp(0.0, 1.0);
    let alpha_mul = (fade * 255.0) as u32;
    if alpha_mul < 12 {
        return;
    }

    // Immediate wide crescent sweeping slightly forward as it fades!
    let r_cur = radius + progress * 4.5;
    let center_shift = (progress - 0.35) * 0.32;
    let tail_a = base_angle - sweep * 0.5 + center_shift;
    let span = sweep * (1.0 - progress * 0.12).max(0.5);

    let bound = (r_cur + max_width + 4.0).ceil() as i32;
    let y0 = (cy - bound).max(0);
    let y1 = (cy + bound).min(SCREEN_H as i32 - 1);
    let x0 = (cx - bound).max(0);
    let x1 = (cx + bound).min(SCREEN_W as i32 - 1);
    let tau = std::f32::consts::TAU;

    for y in y0..=y1 {
        let dy = (y - cy) as f32;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = (x - cx) as f32;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < r_cur - max_width * 2.2 - 2.0 || dist > r_cur + 3.0 {
                continue;
            }
            let mut ang = dy.atan2(dx) - tail_a;
            while ang < 0.0 {
                ang += tau;
            }
            while ang >= tau {
                ang -= tau;
            }
            if ang > span {
                continue;
            }
            let u = ang / span; // 0 = trailing tip, 1 = leading tip
            // Bold classic curved crescent profile: thick belly, razor points at both tips!
            let belly = (u * std::f32::consts::PI).sin().powf(0.75);
            let width = max_width * 1.9 * belly * (1.0 - progress * 0.45);
            let inner_r = r_cur - width;
            if dist > r_cur + 2.0 || dist < inner_r - 2.0 {
                continue;
            }
            // Soft outer/inner glow fringe
            if dist > r_cur || dist < inner_r {
                fb[row + (x as usize)] = add_color(fb[row + (x as usize)], outer_col, (alpha_mul * 78) >> 8);
                continue;
            }
            let v = ((dist - inner_r) / (r_cur - inner_r).max(0.5)).clamp(0.0, 1.0);
            if v > 0.66 {
                let c = blend_color(mid_col, core_col, ((v - 0.66) / 0.34 * 256.0) as u32);
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], c, alpha_mul.min(250));
            } else if v > 0.30 {
                let a = (alpha_mul * (135 + (v * 110.0) as u32)) >> 8;
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], mid_col, a);
            } else {
                let a = (alpha_mul * (60 + (v * 180.0) as u32)) >> 8;
                fb[row + (x as usize)] = add_color(fb[row + (x as usize)], outer_col, a);
            }
        }
    }
}

/// Blit a hand-authored indexed ASCII pixel-art sprite anchored at `(cx, by)` (bottom-center).
/// '.' or ' ' is transparent. `palette(ch)` returns `Option<u32>` color.
pub fn draw_sprite<F>(
    fb: &mut [u32],
    cx: i32,
    by: i32,
    flip_x: bool,
    rows: &[&str],
    palette: F,
) where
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
        if py < 0 || (py as usize) >= SCREEN_H {
            continue;
        }
        let fb_row = (py as usize) * SCREEN_W;
        for (ci, ch) in row.chars().enumerate() {
            if ch == '.' || ch == ' ' {
                continue;
            }
            let Some(col) = palette(ch) else { continue };
            let px = x0 + if flip_x { w - 1 - ci as i32 } else { ci as i32 };
            if px >= 0 && (px as usize) < SCREEN_W {
                fb[fb_row + (px as usize)] = col;
            }
        }
    }
}

/// Filled integer triangle (great for chunky triangular icicle spikes & gothic roof spires!).
#[allow(clippy::too_many_arguments)]
pub fn fill_triangle(
    fb: &mut [u32],
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color: u32,
) {
    let min_x = x0.min(x1).min(x2).max(0);
    let max_x = x0.max(x1).max(x2).min(SCREEN_W as i32 - 1);
    let min_y = y0.min(y1).min(y2).max(0);
    let max_y = y0.max(y1).max(y2).min(SCREEN_H as i32 - 1);
    let edge = |ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32| -> i32 {
        (px - ax) * (by - ay) - (py - ay) * (bx - ax)
    };
    let area = edge(x0, y0, x1, y1, x2, y2);
    if area == 0 {
        return;
    }
    let sign = area.signum();
    for y in min_y..=max_y {
        let row = (y as usize) * SCREEN_W;
        for x in min_x..=max_x {
            let w0 = edge(x1, y1, x2, y2, x, y) * sign;
            let w1 = edge(x2, y2, x0, y0, x, y) * sign;
            let w2 = edge(x0, y0, x1, y1, x, y) * sign;
            if w0 >= 0 && w1 >= 0 && w2 >= 0 {
                fb[row + (x as usize)] = color;
            }
        }
    }
}

/// Smooth radial moody vignette — darker edges, open luminous center (Dead Cells / Hollow Knight!).
pub fn draw_moody_vignette(fb: &mut [u32], tint: u32, strength: u32) {
    let cx = SCREEN_W as f32 * 0.5;
    let cy = SCREEN_H as f32 * 0.5;
    for y in 0..SCREEN_H {
        let dy = ((y as f32 - cy) / cy).abs();
        let dy2 = dy * dy;
        let row = y * SCREEN_W;
        for x in 0..SCREEN_W {
            let dx = ((x as f32 - cx) / cx).abs();
            let d = (dx * dx + dy2).sqrt();
            if d > 0.68 {
                let t = ((d - 0.68) / 0.75).clamp(0.0, 1.0);
                let a = (t * t * strength as f32) as u32;
                if a > 0 {
                    fb[row + x] = blend_color(fb[row + x], tint, a);
                }
            }
        }
    }
}
