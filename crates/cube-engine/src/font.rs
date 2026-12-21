//! High-resolution `960×540` canvas constants + proportional mixed-case (`A–Z`, `a–z`)
//! gothic serif/sans pixel-ink typeface for THE CUBE.

pub const SCREEN_W: usize = 480;
pub const SCREEN_H: usize = 270;
pub const WORLD_W: f32 = 480.0;
pub const WORLD_H: f32 = 270.0;
pub const RENDER_SCALE: f32 = 1.0;

#[inline]
pub fn put_px(fb: &mut [u32], x: i32, y: i32, color: u32) {
    if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
        fb[(y as usize) * SCREEN_W + (x as usize)] = color;
    }
}

pub fn fill_rect(fb: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32) {
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(SCREEN_W as i32).max(0) as usize;
    let y1 = (y + h).min(SCREEN_H as i32).max(0) as usize;
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for py in y0..y1 {
        let row = py * SCREEN_W;
        fb[row + x0..row + x1].fill(color);
    }
}

pub fn fill_rect_alpha(fb: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32, alpha: u32) {
    let a = alpha.min(256);
    if a == 0 {
        return;
    }
    let inv = 256 - a;
    let cr = (color >> 16) & 0xFF;
    let cg = (color >> 8) & 0xFF;
    let cb = color & 0xFF;
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(SCREEN_W as i32).max(0) as usize;
    let y1 = (y + h).min(SCREEN_H as i32).max(0) as usize;
    for py in y0..y1 {
        let row = py * SCREEN_W;
        for px in x0..x1 {
            let bg = fb[row + px];
            let r = (((bg >> 16) & 0xFF) * inv + cr * a) >> 8;
            let g = (((bg >> 8) & 0xFF) * inv + cg * a) >> 8;
            let b = ((bg & 0xFF) * inv + cb * a) >> 8;
            fb[row + px] = (r << 16) | (g << 8) | b;
        }
    }
}

pub fn stroke_rect(fb: &mut [u32], x: i32, y: i32, w: i32, h: i32, color: u32) {
    if w <= 0 || h <= 0 {
        return;
    }
    fill_rect(fb, x, y, w, 1, color);
    fill_rect(fb, x, y + h - 1, w, 1, color);
    fill_rect(fb, x, y, 1, h, color);
    fill_rect(fb, x + w - 1, y, 1, h, color);
}

/// Measure pixel width of `text` using proportional mixed-case glyph widths at `scale`.
pub fn text_width(text: &str, scale: i32) -> i32 {
    let mut w = 0;
    for ch in text.chars() {
        let (_, adv) = glyph(ch);
        w += (adv as i32) * scale;
    }
    w.saturating_sub(scale)
}

/// Draw proportional mixed-case (`A–Z` + `a–z`) text!
/// `scale = 2` is crisp `960×540` body/UI size (~18px line height); `scale = 3..6` for display titles.
pub fn draw_text(fb: &mut [u32], x: i32, y: i32, text: &str, color: u32, scale: i32) {
    let mut cx = x;
    for ch in text.chars() {
        let (rows, adv) = glyph(ch);
        for (ry, &bits) in rows.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for rx in 0..6 {
                if (bits & (1 << (5 - rx))) != 0 {
                    fill_rect(
                        fb,
                        cx + rx * scale,
                        y + (ry as i32) * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
        cx += (adv as i32) * scale;
    }
}

pub fn draw_text_shadow(fb: &mut [u32], x: i32, y: i32, text: &str, color: u32, scale: i32) {
    let off = scale.max(1);
    draw_text(fb, x + off, y + off, text, 0x05050B, scale);
    draw_text(fb, x, y, text, color, scale);
}

pub fn draw_text_centered(fb: &mut [u32], cx: i32, y: i32, text: &str, color: u32, scale: i32) {
    let w = text_width(text, scale);
    draw_text_shadow(fb, cx - w / 2, y, text, color, scale);
}

/// Wide letter-spaced gothic display title (Hollow Knight / Ender Lilies area & boss headers!).
pub fn draw_gothic_header(
    fb: &mut [u32],
    cx: i32,
    y: i32,
    text: &str,
    color: u32,
    scale: i32,
    tracking: i32,
) {
    let upper = text.to_uppercase();
    let mut total = 0;
    for ch in upper.chars() {
        let (_, adv) = glyph(ch);
        total += (adv as i32) * scale + tracking;
    }
    total = (total - tracking).max(0);
    let mut x = cx - total / 2;
    for ch in upper.chars() {
        let (rows, adv) = glyph(ch);
        for (ry, &bits) in rows.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            for rx in 0..6 {
                if (bits & (1 << (5 - rx))) != 0 {
                    fill_rect(
                        fb,
                        x + rx * scale + 2,
                        y + (ry as i32) * scale + 2,
                        scale,
                        scale,
                        0x04040A,
                    );
                    fill_rect(
                        fb,
                        x + rx * scale,
                        y + (ry as i32) * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
        x += (adv as i32) * scale + tracking;
    }
}

/// 6×9 proportional glyph grid (rows 0..6 = cap/ascender to baseline; rows 7..8 = true descenders!).
/// Each row uses 6 bits (`0x20` = left col 0 .. `0x01` = right col 5). Returns `([u8; 9], advance)`.
fn glyph(ch: char) -> ([u8; 9], u8) {
    match ch {
        ' ' => ([0; 9], 4),
        // --- Uppercase (cap height rows 0..=6) ---
        'A' => ([0x0C, 0x12, 0x21, 0x21, 0x3F, 0x21, 0x21, 0, 0], 7),
        'B' => ([0x3E, 0x21, 0x21, 0x3E, 0x21, 0x21, 0x3E, 0, 0], 7),
        'C' => ([0x1E, 0x21, 0x20, 0x20, 0x20, 0x21, 0x1E, 0, 0], 7),
        'D' => ([0x3C, 0x22, 0x21, 0x21, 0x21, 0x22, 0x3C, 0, 0], 7),
        'E' => ([0x3F, 0x20, 0x20, 0x3C, 0x20, 0x20, 0x3F, 0, 0], 7),
        'F' => ([0x3F, 0x20, 0x20, 0x3C, 0x20, 0x20, 0x20, 0, 0], 7),
        'G' => ([0x1E, 0x21, 0x20, 0x27, 0x21, 0x21, 0x1E, 0, 0], 7),
        'H' => ([0x21, 0x21, 0x21, 0x3F, 0x21, 0x21, 0x21, 0, 0], 7),
        'I' => ([0x38, 0x10, 0x10, 0x10, 0x10, 0x10, 0x38, 0, 0], 5),
        'J' => ([0x0F, 0x02, 0x02, 0x02, 0x22, 0x22, 0x1C, 0, 0], 7),
        'K' => ([0x22, 0x24, 0x28, 0x30, 0x28, 0x24, 0x22, 0, 0], 7),
        'L' => ([0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x3F, 0, 0], 7),
        'M' => ([0x21, 0x33, 0x2D, 0x2D, 0x21, 0x21, 0x21, 0, 0], 7),
        'N' => ([0x21, 0x31, 0x29, 0x25, 0x23, 0x21, 0x21, 0, 0], 7),
        'O' => ([0x1E, 0x21, 0x21, 0x21, 0x21, 0x21, 0x1E, 0, 0], 7),
        'P' => ([0x3E, 0x21, 0x21, 0x3E, 0x20, 0x20, 0x20, 0, 0], 7),
        'Q' => ([0x1E, 0x21, 0x21, 0x21, 0x25, 0x22, 0x1D, 0, 0], 7),
        'R' => ([0x3E, 0x21, 0x21, 0x3E, 0x28, 0x24, 0x22, 0, 0], 7),
        'S' => ([0x1F, 0x20, 0x20, 0x1E, 0x01, 0x01, 0x3E, 0, 0], 7),
        'T' => ([0x3E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0, 0], 6),
        'U' => ([0x21, 0x21, 0x21, 0x21, 0x21, 0x21, 0x1E, 0, 0], 7),
        'V' => ([0x21, 0x21, 0x21, 0x21, 0x12, 0x12, 0x0C, 0, 0], 7),
        'W' => ([0x21, 0x21, 0x21, 0x2D, 0x2D, 0x33, 0x21, 0, 0], 7),
        'X' => ([0x21, 0x12, 0x0C, 0x0C, 0x12, 0x21, 0x21, 0, 0], 7),
        'Y' => ([0x22, 0x22, 0x14, 0x08, 0x08, 0x08, 0x08, 0, 0], 6),
        'Z' => ([0x3F, 0x02, 0x04, 0x08, 0x10, 0x20, 0x3F, 0, 0], 7),

        // --- True Lowercase (x-height rows 2..=6, descenders rows 7..=8!) ---
        'a' => ([0, 0, 0x1C, 0x02, 0x1E, 0x22, 0x1F, 0, 0], 6),
        'b' => ([0x20, 0x20, 0x3C, 0x22, 0x22, 0x22, 0x3C, 0, 0], 6),
        'c' => ([0, 0, 0x1E, 0x20, 0x20, 0x20, 0x1E, 0, 0], 6),
        'd' => ([0x02, 0x02, 0x1E, 0x22, 0x22, 0x22, 0x1E, 0, 0], 6),
        'e' => ([0, 0, 0x1C, 0x22, 0x3E, 0x20, 0x1E, 0, 0], 6),
        'f' => ([0x0E, 0x10, 0x3C, 0x10, 0x10, 0x10, 0x10, 0, 0], 5),
        'g' => ([0, 0, 0x1E, 0x22, 0x22, 0x1E, 0x02, 0x22, 0x1C], 6),
        'h' => ([0x20, 0x20, 0x3C, 0x22, 0x22, 0x22, 0x22, 0, 0], 6),
        'i' => ([0x10, 0, 0x30, 0x10, 0x10, 0x10, 0x38, 0, 0], 4),
        'j' => ([0x08, 0, 0x18, 0x08, 0x08, 0x08, 0x08, 0x28, 0x10], 5),
        'k' => ([0x20, 0x20, 0x24, 0x28, 0x30, 0x28, 0x24, 0, 0], 6),
        'l' => ([0x30, 0x10, 0x10, 0x10, 0x10, 0x10, 0x38, 0, 0], 4),
        'm' => ([0, 0, 0x36, 0x2D, 0x2D, 0x21, 0x21, 0, 0], 7),
        'n' => ([0, 0, 0x3C, 0x22, 0x22, 0x22, 0x22, 0, 0], 6),
        'o' => ([0, 0, 0x1C, 0x22, 0x22, 0x22, 0x1C, 0, 0], 6),
        'p' => ([0, 0, 0x3C, 0x22, 0x22, 0x3C, 0x20, 0x20, 0x20], 6),
        'q' => ([0, 0, 0x1E, 0x22, 0x22, 0x1E, 0x02, 0x02, 0x02], 6),
        'r' => ([0, 0, 0x2C, 0x32, 0x20, 0x20, 0x20, 0, 0], 5),
        's' => ([0, 0, 0x1E, 0x20, 0x1C, 0x02, 0x3C, 0, 0], 6),
        't' => ([0x10, 0x10, 0x3C, 0x10, 0x10, 0x12, 0x0C, 0, 0], 5),
        'u' => ([0, 0, 0x22, 0x22, 0x22, 0x26, 0x1A, 0, 0], 6),
        'v' => ([0, 0, 0x22, 0x22, 0x22, 0x14, 0x08, 0, 0], 6),
        'w' => ([0, 0, 0x21, 0x21, 0x2D, 0x33, 0x21, 0, 0], 7),
        'x' => ([0, 0, 0x22, 0x14, 0x08, 0x14, 0x22, 0, 0], 6),
        'y' => ([0, 0, 0x22, 0x22, 0x22, 0x1E, 0x02, 0x22, 0x1C], 6),
        'z' => ([0, 0, 0x3E, 0x04, 0x08, 0x10, 0x3E, 0, 0], 6),

        // --- Digits & Punctuation ---
        '0' => ([0x1C, 0x22, 0x26, 0x2A, 0x32, 0x22, 0x1C, 0, 0], 6),
        '1' => ([0x08, 0x18, 0x08, 0x08, 0x08, 0x08, 0x1C, 0, 0], 5),
        '2' => ([0x1C, 0x22, 0x02, 0x0C, 0x10, 0x20, 0x3E, 0, 0], 6),
        '3' => ([0x3E, 0x04, 0x08, 0x0C, 0x02, 0x22, 0x1C, 0, 0], 6),
        '4' => ([0x04, 0x0C, 0x14, 0x24, 0x3E, 0x04, 0x04, 0, 0], 6),
        '5' => ([0x3E, 0x20, 0x3C, 0x02, 0x02, 0x22, 0x1C, 0, 0], 6),
        '6' => ([0x0C, 0x10, 0x20, 0x3C, 0x22, 0x22, 0x1C, 0, 0], 6),
        '7' => ([0x3E, 0x02, 0x04, 0x08, 0x10, 0x10, 0x10, 0, 0], 6),
        '8' => ([0x1C, 0x22, 0x22, 0x1C, 0x22, 0x22, 0x1C, 0, 0], 6),
        '9' => ([0x1C, 0x22, 0x22, 0x1E, 0x02, 0x04, 0x18, 0, 0], 6),
        ':' => ([0, 0, 0x10, 0x10, 0, 0x10, 0x10, 0, 0], 4),
        '-' => ([0, 0, 0, 0x3C, 0, 0, 0, 0, 0], 5),
        '+' => ([0, 0x08, 0x08, 0x3E, 0x08, 0x08, 0, 0, 0], 6),
        '/' => ([0x02, 0x04, 0x04, 0x08, 0x10, 0x10, 0x20, 0, 0], 6),
        '.' => ([0, 0, 0, 0, 0, 0x18, 0x18, 0, 0], 4),
        ',' => ([0, 0, 0, 0, 0, 0x10, 0x10, 0x20, 0], 4),
        '!' => ([0x10, 0x10, 0x10, 0x10, 0x10, 0, 0x10, 0, 0], 4),
        '?' => ([0x1C, 0x22, 0x02, 0x0C, 0x08, 0, 0x08, 0, 0], 6),
        '\'' => ([0x10, 0x10, 0x20, 0, 0, 0, 0, 0, 0], 3),
        '[' => ([0x38, 0x20, 0x20, 0x20, 0x20, 0x20, 0x38, 0, 0], 5),
        ']' => ([0x38, 0x08, 0x08, 0x08, 0x08, 0x08, 0x38, 0, 0], 5),
        '(' => ([0x08, 0x10, 0x20, 0x20, 0x20, 0x10, 0x08, 0, 0], 5),
        ')' => ([0x20, 0x10, 0x08, 0x08, 0x08, 0x10, 0x20, 0, 0], 5),
        '>' => ([0, 0x20, 0x10, 0x08, 0x10, 0x20, 0, 0, 0], 5),
        '<' => ([0, 0x08, 0x10, 0x20, 0x10, 0x08, 0, 0, 0], 5),
        '^' => ([0x08, 0x14, 0x22, 0, 0, 0, 0, 0, 0], 6),
        '%' => ([0x32, 0x34, 0x04, 0x08, 0x10, 0x16, 0x26, 0, 0], 7),
        '&' => ([0x18, 0x24, 0x24, 0x18, 0x2A, 0x24, 0x1A, 0, 0], 7),
        '·' => ([0, 0, 0, 0x18, 0x18, 0, 0, 0, 0], 4),
        '|' => ([0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0, 0], 4),
        _ => ([0; 9], 4),
    }
}
