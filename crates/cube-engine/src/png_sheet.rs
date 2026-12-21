//! Zero-dependency runtime RGBA sprite override bank (`assets/sprites/*.png`).
//! Drop PNGs exported from Aseprite (or any pixel art editor) into `assets/sprites/`
//! and press F5 in-game to hot-reload them live!

use crate::font::{put_px, SCREEN_H, SCREEN_W};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum SpriteKey {
    Cube = 0,
    Ashton = 1,
    Merchant = 2,
    KilnWarden = 3,
    AshHusk = 4,
    CenserWisp = 5,
    ShieldAcolyte = 6,
    KilnBrute = 7,
}

pub const SPRITE_KEY_COUNT: usize = 8;

#[derive(Clone)]
pub struct SpriteImage {
    pub w: usize,
    pub h: usize,
    /// `0xAARRGGBB`
    pub pixels: Vec<u32>,
}

#[derive(Clone)]
pub struct SpriteBank {
    slots: [Option<SpriteImage>; SPRITE_KEY_COUNT],
}

impl Default for SpriteBank {
    fn default() -> Self {
        Self::new()
    }
}

impl SpriteBank {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
        }
    }

    pub fn set_rgba(&mut self, key: SpriteKey, w: usize, h: usize, rgba: &[u8]) -> bool {
        let Some(px_count) = w.checked_mul(h) else {
            return false;
        };
        let Some(byte_len) = px_count.checked_mul(4) else {
            return false;
        };
        if w == 0 || h == 0 || w > 512 || h > 512 || rgba.len() < byte_len {
            return false;
        }
        let mut pixels = Vec::with_capacity(px_count);
        for i in 0..px_count {
            let o = i * 4;
            let a = rgba[o + 3] as u32;
            let r = rgba[o] as u32;
            let g = rgba[o + 1] as u32;
            let b = rgba[o + 2] as u32;
            pixels.push((a << 24) | (r << 16) | (g << 8) | b);
        }
        self.slots[key as usize] = Some(SpriteImage { w, h, pixels });
        true
    }

    pub fn has(&self, key: SpriteKey) -> bool {
        self.slots[key as usize].is_some()
    }

    /// Blit a custom PNG sprite anchored at bottom-center `(cx, by)` with optional horizontal flip.
    /// Returns `true` if an override was drawn, `false` to fall back to the built-in sprite.
    pub fn blit_bottom_center(
        &self,
        key: SpriteKey,
        fb: &mut [u32],
        cx: i32,
        by: i32,
        flip_x: bool,
        flash_white: bool,
    ) -> bool {
        let Some(img) = &self.slots[key as usize] else {
            return false;
        };
        let x0 = cx - (img.w as i32) / 2;
        let y0 = by - img.h as i32;
        for py in 0..img.h {
            let dy = y0 + py as i32;
            if dy < 0 || dy >= SCREEN_H as i32 {
                continue;
            }
            for px in 0..img.w {
                let sx = if flip_x { img.w - 1 - px } else { px };
                let dx = x0 + px as i32;
                if dx < 0 || dx >= SCREEN_W as i32 {
                    continue;
                }
                let p = img.pixels[py * img.w + sx];
                let a = (p >> 24) & 0xFF;
                if a >= 128 {
                    let col = if flash_white { 0xFFFFFF } else { p & 0x00FF_FFFF };
                    put_px(fb, dx, dy, col);
                }
            }
        }
        true
    }
}
