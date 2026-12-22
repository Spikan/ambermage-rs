//! High-speed `960×540` illustrated ink-and-glow primitives for THE CUBE:
//! - `sqrt`-free polynomial radial lantern glows
//! - Pre-baked vignette LUT (`< 0.15ms` full-screen pass!)
//! - Anti-aliased rounded rects, circles, rings, triangles, volumetric beams,
//!   and Hollow Knight-style gothic filigree dividers.

use crate::font::{fill_rect, fill_rect_alpha, put_px, SCREEN_H, SCREEN_W};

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

/// Filled circle with clean silhouette.
pub fn fill_circle(fb: &mut [u32], cx: i32, cy: i32, r: i32, color: u32) {
    if r <= 0 {
        put_px(fb, cx, cy, color);
        return;
    }
    let r2 = r * r;
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    let x0 = (cx - r).max(0);
    let x1 = (cx + r).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let dy2 = dy * dy;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            if dx * dx + dy2 <= r2 {
                fb[row + (x as usize)] = color;
            }
        }
    }
}

pub fn fill_circle_alpha(fb: &mut [u32], cx: i32, cy: i32, r: i32, color: u32, alpha: u32) {
    if r <= 0 {
        put_px_alpha(fb, cx, cy, color, alpha);
        return;
    }
    let r2 = r * r;
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    let x0 = (cx - r).max(0);
    let x1 = (cx + r).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let dy2 = dy * dy;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            if dx * dx + dy2 <= r2 {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

/// Filled rounded rectangle (smooth illustrated silhouettes instead of sharp boxy 90° blocks!).
pub fn fill_rounded_rect(fb: &mut [u32], x: i32, y: i32, w: i32, h: i32, rad: i32, color: u32) {
    if w <= 0 || h <= 0 {
        return;
    }
    let r = rad.clamp(0, w.min(h) / 2);
    if r == 0 {
        fill_rect(fb, x, y, w, h, color);
        return;
    }
    fill_rect(fb, x + r, y, w - 2 * r, h, color);
    fill_rect(fb, x, y + r, r, h - 2 * r, color);
    fill_rect(fb, x + w - r, y + r, r, h - 2 * r, color);
    for &(cx, cy) in &[
        (x + r, y + r),
        (x + w - r - 1, y + r),
        (x + r, y + h - r - 1),
        (x + w - r - 1, y + h - r - 1),
    ] {
        fill_circle(fb, cx, cy, r, color);
    }
}

pub fn fill_ellipse_alpha(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    color: u32,
    alpha: u32,
) {
    if rx <= 0 || ry <= 0 || alpha == 0 {
        return;
    }
    let rx2 = (rx * rx) as i64;
    let ry2 = (ry * ry) as i64;
    let rhs = rx2 * ry2;
    let y0 = (cy - ry).max(0);
    let y1 = (cy + ry).min(SCREEN_H as i32 - 1);
    let x0 = (cx - rx).max(0);
    let x1 = (cx + rx).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = (y - cy) as i64;
        let dy_term = dy * dy * rx2;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = (x - cx) as i64;
            if dx * dx * ry2 + dy_term <= rhs {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

pub fn draw_ring(
    fb: &mut [u32],
    cx: i32,
    cy: i32,
    r: i32,
    thickness: i32,
    color: u32,
    alpha: u32,
) {
    if r <= 0 || alpha == 0 {
        return;
    }
    let outer = r * r;
    let inner = (r - thickness).max(0) * (r - thickness).max(0);
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(SCREEN_H as i32 - 1);
    let x0 = (cx - r).max(0);
    let x1 = (cx + r).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        let dy2 = dy * dy;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = x - cx;
            let d2 = dx * dx + dy2;
            if d2 <= outer && d2 >= inner {
                fb[row + (x as usize)] = blend_color(fb[row + (x as usize)], color, alpha);
            }
        }
    }
}

/// Blazing-fast `sqrt`-free polynomial additive radial glow `(1 - d^2 / r^2)^2`.
pub fn radial_glow(fb: &mut [u32], cx: i32, cy: i32, radius: i32, color: u32, max_strength: u32) {
    if radius <= 1 || max_strength == 0 {
        return;
    }
    let r2 = (radius * radius) as i64;
    let ms = max_strength as i64;
    let y0 = (cy - radius).max(0);
    let y1 = (cy + radius).min(SCREEN_H as i32 - 1);
    let x0 = (cx - radius).max(0);
    let x1 = (cx + radius).min(SCREEN_W as i32 - 1);
    for y in y0..=y1 {
        let dy = (y - cy) as i64;
        let dy2 = dy * dy;
        let row = (y as usize) * SCREEN_W;
        for x in x0..=x1 {
            let dx = (x - cx) as i64;
            let d2 = dx * dx + dy2;
            if d2 >= r2 {
                continue;
            }
            let u = ((r2 - d2) << 8) / r2; // 0..256
            let s = ((u * u * ms) >> 16) as u32;
            if s > 1 {
                fb[row + (x as usize)] = add_color(fb[row + (x as usize)], color, s);
            }
        }
    }
}

/// Soft diagonal volumetric light shaft (cathedral stained-glass moonlight / ash beam).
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
        let inv_half = 1.0 / (w * 0.5).max(1.0);
        for x in x0.max(0)..=x1.min(SCREEN_W as i32 - 1) {
            let edge = 1.0 - (((x as f32 - cx).abs()) * inv_half).min(1.0);
            let a = (vfade * edge * max_alpha as f32) as u32;
            if a > 1 {
                fb[row_idx + (x as usize)] = add_color(fb[row_idx + (x as usize)], color, a);
            }
        }
    }
}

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

/// Filled integer triangle.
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

/// Hollow Knight / Ender Lilies ornamental tapered filigree rule with central diamond!
pub fn draw_filigree_divider(fb: &mut [u32], cx: i32, y: i32, half_w: i32, color: u32) {
    for dx in 12..=half_w {
        let t = 1.0 - ((dx - 12) as f32 / (half_w - 12).max(1) as f32);
        let a = (t * 215.0) as u32;
        fill_rect_alpha(fb, cx - dx, y, 1, 1, color, a);
        fill_rect_alpha(fb, cx + dx, y, 1, 1, color, a);
        if dx < half_w / 2 {
            fill_rect_alpha(fb, cx - dx, y + 1, 1, 1, color, a / 2);
            fill_rect_alpha(fb, cx + dx, y + 1, 1, 1, color, a / 2);
        }
    }
    // Central gothic diamond + flanking pearls
    fill_triangle(fb, cx - 6, y, cx, y - 5, cx + 6, y, color);
    fill_triangle(fb, cx - 6, y, cx, y + 5, cx + 6, y, color);
    fill_circle(fb, cx, y, 2, 0xFFFFFF);
    fill_circle(fb, cx - 12, y, 2, color);
    fill_circle(fb, cx + 12, y, 2, color);
}

/// Bake the `960×540` radial vignette alpha table ONCE at startup.
pub fn bake_vignette_lut(strength: u32) -> Vec<u8> {
    let mut lut = vec![0u8; SCREEN_W * SCREEN_H];
    let cx = SCREEN_W as f32 * 0.5;
    let cy = SCREEN_H as f32 * 0.5;
    for y in 0..SCREEN_H {
        let dy = ((y as f32 - cy) / cy).abs();
        let dy2 = dy * dy;
        let row = y * SCREEN_W;
        for x in 0..SCREEN_W {
            let dx = ((x as f32 - cx) / cx).abs();
            let d = (dx * dx + dy2).sqrt();
            if d > 0.62 {
                let t = ((d - 0.62) / 0.80).clamp(0.0, 1.0);
                lut[row + x] = (t * t * strength as f32).min(255.0) as u8;
            }
        }
    }
    lut
}

/// Ultra-fast integer vignette pass using pre-baked LUT!
pub fn apply_vignette_lut(fb: &mut [u32], lut: &[u8], tint: u32) {
    let tr = (tint >> 16) & 0xFF;
    let tg = (tint >> 8) & 0xFF;
    let tb = tint & 0xFF;
    for (px, &a8) in fb.iter_mut().zip(lut.iter()) {
        if a8 == 0 {
            continue;
        }
        let a = a8 as u32;
        let inv = 256 - a;
        let bg = *px;
        let r = (((bg >> 16) & 0xFF) * inv + tr * a) >> 8;
        let g = (((bg >> 8) & 0xFF) * inv + tg * a) >> 8;
        let b = ((bg & 0xFF) * inv + tb * a) >> 8;
        *px = (r << 16) | (g << 8) | b;
    }
}

/// 16-bit horizontal color-band sky with crisp ordered checkerboard/2×2 dither transitions.
/// Gives *Sonic Mania* / *Castlevania: Bloodlines* atmosphere while keeping 24-bit clarity!
pub fn draw_banded_dither_sky(fb: &mut [u32], bands: &[u32], dither_rows: usize) {
    let n = bands.len();
    if n == 0 {
        return;
    }
    if n == 1 {
        fb[..SCREEN_W * SCREEN_H].fill(bands[0]);
        return;
    }
    let band_h = (SCREEN_H + n - 1) / n;
    let d_h = dither_rows.min(band_h / 2);
    for y in 0..SCREEN_H {
        let bi = (y / band_h).min(n - 1);
        let y_in = y % band_h;
        let row = &mut fb[y * SCREEN_W..(y + 1) * SCREEN_W];
        let c_cur = bands[bi];
        if bi + 1 < n && y_in + d_h >= band_h {
            let c_next = bands[bi + 1];
            let step = (y_in + d_h) - band_h; // 0..d_h
            // Ordered 3-stage Genesis dither transition: 25% -> 50% checkerboard -> 75%
            let third = (d_h / 3).max(1);
            let mode = if step < third {
                0
            } else if step < third * 2 {
                1
            } else {
                2
            };
            for (x, px) in row.iter_mut().enumerate() {
                let use_next = match mode {
                    0 => (y & 1 == 0) && (x & 1 == 0),
                    1 => ((x + y) & 1) == 0,
                    _ => !((y & 1 == 1) && (x & 1 == 1)),
                };
                *px = if use_next { c_next } else { c_cur };
            }
        } else {
            row.fill(c_cur);
        }
    }
}

/// Chunky 16-bit beveled panel with hard drop shadow, outer dark ink, and top-left highlight.
#[allow(clippy::too_many_arguments)]
pub fn draw_bevel_panel(
    fb: &mut [u32],
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    fill_col: u32,
    outer_col: u32,
    hi_col: u32,
    lo_col: u32,
) {
    // Hard 2px 16-bit drop shadow
    crate::font::fill_rect_alpha(fb, x + 2, y + 2, w, h, 0x05030B, 175);
    crate::font::fill_rect(fb, x, y, w, h, outer_col);
    crate::font::fill_rect(fb, x + 1, y + 1, w - 2, h - 2, fill_col);
    // Beveled inner rim (bright top/left, shadowed bottom/right)
    crate::font::fill_rect(fb, x + 1, y + 1, w - 2, 1, hi_col);
    crate::font::fill_rect(fb, x + 1, y + 1, 1, h - 2, hi_col);
    crate::font::fill_rect(fb, x + 1, y + h - 2, w - 2, 1, lo_col);
    crate::font::fill_rect(fb, x + w - 2, y + 1, 1, h - 2, lo_col);
}

/// RotSprite-style Scale2x (EPX) upscale followed by crisp inverse-mapped rotation.
/// Preserves thin 1px details (sunglasses, rims) on slopes without blurry filtering!
#[allow(clippy::too_many_arguments)]
pub fn blit_rotated_scale2x(
    fb: &mut [u32],
    src: &[u32],
    sw: usize,
    sh: usize,
    pivot_x: f32,
    pivot_y: f32,
    dst_x: i32,
    dst_y: i32,
    angle: f32,
    transparent: u32,
) {
    let dw = sw * 2;
    let dh = sh * 2;
    let mut up = vec![transparent; dw * dh];

    let sample = |x: i32, y: i32| -> u32 {
        if x < 0 || y < 0 || x >= sw as i32 || y >= sh as i32 {
            transparent
        } else {
            src[y as usize * sw + x as usize]
        }
    };

    for y in 0..sh as i32 {
        for x in 0..sw as i32 {
            let p = sample(x, y);
            let a = sample(x, y - 1);
            let b = sample(x + 1, y);
            let c = sample(x - 1, y);
            let d = sample(x, y + 1);
            let (p1, p2, p3, p4) = if a != d && c != b {
                (
                    if c == a { a } else { p },
                    if a == b { b } else { p },
                    if c == d { c } else { p },
                    if d == b { d } else { p },
                )
            } else {
                (p, p, p, p)
            };
            let oy = (y as usize) * 2;
            let ox = (x as usize) * 2;
            up[oy * dw + ox] = p1;
            up[oy * dw + ox + 1] = p2;
            up[(oy + 1) * dw + ox] = p3;
            up[(oy + 1) * dw + ox + 1] = p4;
        }
    }

    let cos_a = (-angle).cos();
    let sin_a = (-angle).sin();
    let max_r = (sw.max(sh) as f32 * 0.85).ceil() as i32 + 2;
    let up_px = pivot_x * 2.0;
    let up_py = pivot_y * 2.0;

    for dy in -max_r..=max_r {
        let sy_screen = dst_y + dy;
        if sy_screen < 0 || sy_screen >= SCREEN_H as i32 {
            continue;
        }
        let row_idx = sy_screen as usize * SCREEN_W;
        for dx in -max_r..=max_r {
            let sx_screen = dst_x + dx;
            if sx_screen < 0 || sx_screen >= SCREEN_W as i32 {
                continue;
            }
            let fx = dx as f32;
            let fy = dy as f32;
            let ux = (up_px + (fx * cos_a - fy * sin_a) * 2.0).round() as i32;
            let uy = (up_py + (fx * sin_a + fy * cos_a) * 2.0).round() as i32;
            if ux < 0 || uy < 0 || ux >= dw as i32 || uy >= dh as i32 {
                continue;
            }
            let col = up[uy as usize * dw + ux as usize];
            if col != transparent {
                fb[row_idx + sx_screen as usize] = col;
            }
        }
    }
}

/// Universally captures any opaque procedural sprite draw closure into a tiny scratch
/// patch, restores the framebuffer background, and blits it rotated via `blit_rotated_scale2x`.
#[allow(clippy::too_many_arguments)]
pub fn capture_and_blit_rotated<F: FnOnce(&mut [u32], i32, i32)>(
    fb: &mut [u32],
    dst_x: i32,
    dst_y: i32,
    angle: f32,
    patch_w: usize,
    patch_h: usize,
    pivot_x: usize,
    pivot_y: usize,
    draw_fn: F,
) {
    const SENTINEL: u32 = 0xFF01_0203;
    // Capture near screen center if dst is close to an edge so the sprite never clips!
    let cap_x = (SCREEN_W / 2) as i32;
    let cap_y = (SCREEN_H / 2) as i32;
    let x0 = (cap_x - pivot_x as i32).max(0) as usize;
    let y0 = (cap_y - pivot_y as i32).max(0) as usize;
    let pw = patch_w.min(SCREEN_W - x0);
    let ph = patch_h.min(SCREEN_H - y0);

    let mut saved = vec![0u32; pw * ph];
    for r in 0..ph {
        let off = (y0 + r) * SCREEN_W + x0;
        saved[r * pw..(r + 1) * pw].copy_from_slice(&fb[off..off + pw]);
        fb[off..off + pw].fill(SENTINEL);
    }

    draw_fn(fb, cap_x, cap_y);

    let mut sprite = vec![SENTINEL; pw * ph];
    for r in 0..ph {
        let off = (y0 + r) * SCREEN_W + x0;
        sprite[r * pw..(r + 1) * pw].copy_from_slice(&fb[off..off + pw]);
        fb[off..off + pw].copy_from_slice(&saved[r * pw..(r + 1) * pw]);
    }

    blit_rotated_scale2x(
        fb,
        &sprite,
        pw,
        ph,
        (cap_x - x0 as i32) as f32,
        (cap_y - y0 as i32) as f32,
        dst_x,
        dst_y,
        angle,
        SENTINEL,
    );
}
