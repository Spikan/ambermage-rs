//! 8 bespoke physical Relics designed specifically for THE CUBE's pure-collision,
//! ice-skating, bell-bouncing, projectile-parrying, and frost-spike gameplay!
//! Zero legacy wizard projectiles or dead stats.

use crate::font::{fill_rect, put_px};
use crate::gfx::{draw_line, draw_ring, fill_circle, fill_triangle, radial_glow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    RimeHeart,        // +2 Max HP & full heal
    QuicksilverGlaze, // +20% Double-Tap Skate & Launch velocity
    IroncladRime,     // +2 Frost Armor pips (auto-regenerates to 2 at Cryo Fonts!)
    BellClapper,      // Bouncing off Tarnished Bells or Censer Wisps emits a 2-dmg sonic ring
    GlacierCore,      // +1 Tackle & Launch collision damage
    MirrorShades,     // Parrying projectiles deals 2x damage (4) & restores +1 Frost Armor
    GildedFrost,      // 2x Gold from Ash Coffers & defeated foes
    SpireKeystone,    // Act I Summit Relic: +1 collision damage & swift skate
}

impl ItemId {
    pub const ALL: [ItemId; 8] = [
        ItemId::RimeHeart,
        ItemId::QuicksilverGlaze,
        ItemId::IroncladRime,
        ItemId::BellClapper,
        ItemId::GlacierCore,
        ItemId::MirrorShades,
        ItemId::GildedFrost,
        ItemId::SpireKeystone,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ItemId::RimeHeart => "Rime Heart",
            ItemId::QuicksilverGlaze => "Quicksilver Glaze",
            ItemId::IroncladRime => "Ironclad Rime",
            ItemId::BellClapper => "Resonant Clapper",
            ItemId::GlacierCore => "Glacier Core",
            ItemId::MirrorShades => "Mirror Shades",
            ItemId::GildedFrost => "Gilded Frost",
            ItemId::SpireKeystone => "Spire Keystone",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            ItemId::RimeHeart => "+2 Max Frost Vessel & full restore",
            ItemId::QuicksilverGlaze => "Faster Ice-Skate glide & Aimed Launch",
            ItemId::IroncladRime => "+2 Frost Armor (reforms at Sanctuary)",
            ItemId::BellClapper => "Bell & Wisp bounces unleash sonic wave",
            ItemId::GlacierCore => "+1 impact damage on Tackle & Launch",
            ItemId::MirrorShades => "Reflected bolts deal 4 dmg & mend armor",
            ItemId::GildedFrost => "Doubles gold from coffers & fallen foes",
            ItemId::SpireKeystone => "Act I Keystone: +1 damage & swift skate",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            ItemId::RimeHeart => 0x62D8FF,
            ItemId::QuicksilverGlaze => 0x70FFDF,
            ItemId::IroncladRime => 0x94B8FF,
            ItemId::BellClapper => 0xFFE27A,
            ItemId::GlacierCore => 0x9DEFFF,
            ItemId::MirrorShades => 0xE2C8FF,
            ItemId::GildedFrost => 0xFFC947,
            ItemId::SpireKeystone => 0xFFF2A6,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub max_hp: i32,
    pub bonus_damage: i32,
    pub skate_bonus: f32,
    pub launch_bonus: f32,
    pub base_armor: i32,
    pub bell_shockwave: bool,
    pub mirror_parry: bool,
    pub double_gold: bool,
}

impl Stats {
    pub fn from_items(items: &[ItemId]) -> Self {
        let mut s = Self {
            max_hp: 6,
            bonus_damage: 0,
            skate_bonus: 0.0,
            launch_bonus: 0.0,
            base_armor: 1,
            bell_shockwave: false,
            mirror_parry: false,
            double_gold: false,
        };
        for &it in items {
            match it {
                ItemId::RimeHeart => s.max_hp += 2,
                ItemId::QuicksilverGlaze => {
                    s.skate_bonus += 0.55;
                    s.launch_bonus += 0.75;
                }
                ItemId::IroncladRime => s.base_armor += 2,
                ItemId::BellClapper => s.bell_shockwave = true,
                ItemId::GlacierCore => s.bonus_damage += 1,
                ItemId::MirrorShades => s.mirror_parry = true,
                ItemId::GildedFrost => s.double_gold = true,
                ItemId::SpireKeystone => {
                    s.bonus_damage += 1;
                    s.skate_bonus += 0.35;
                    s.launch_bonus += 0.45;
                }
            }
        }
        s
    }
}

/// Draw a crisp 20×20 hi-res illustrated gothic relic medallion at `(x, y)` (top-left).
pub fn draw_item_icon(fb: &mut [u32], x: i32, y: i32, id: ItemId) {
    let col = id.color();
    let (cx, cy) = (x + 10, y + 10);
    radial_glow(fb, cx, cy, 14, col, 64);
    fill_circle(fb, cx, cy, 10, 0x0A0812);
    fill_circle(fb, cx, cy, 8, 0x181729);
    draw_ring(fb, cx, cy, 9, 1, col, 210);
    match id {
        ItemId::RimeHeart => {
            fill_circle(fb, cx - 2, cy - 1, 3, col);
            fill_circle(fb, cx + 2, cy - 1, 3, col);
            fill_triangle(fb, cx - 5, cy, cx + 5, cy, cx, cy + 6, col);
            put_px(fb, cx - 2, cy - 2, 0xFFFFFF);
        }
        ItemId::QuicksilverGlaze => {
            draw_line(fb, cx - 5, cy + 3, cx + 5, cy - 3, 2, col);
            draw_line(fb, cx - 3, cy + 5, cx + 5, cy + 1, 1, 0xFFFFFF);
        }
        ItemId::IroncladRime => {
            fill_rect(fb, cx - 4, cy - 5, 8, 7, col);
            fill_triangle(fb, cx - 4, cy + 2, cx + 4, cy + 2, cx, cy + 6, col);
            fill_rect(fb, cx - 1, cy - 4, 2, 8, 0xFFFFFF);
        }
        ItemId::BellClapper => {
            fill_circle(fb, cx, cy - 1, 4, col);
            fill_rect(fb, cx - 5, cy + 1, 10, 2, col);
            fill_circle(fb, cx, cy + 5, 2, 0x7CF3FF);
        }
        ItemId::GlacierCore => {
            fill_triangle(fb, cx, cy - 6, cx - 5, cy + 3, cx + 5, cy + 3, col);
            fill_triangle(fb, cx, cy + 6, cx - 4, cy - 2, cx + 4, cy - 2, 0xFFFFFF);
        }
        ItemId::MirrorShades => {
            fill_rect(fb, cx - 6, cy - 2, 5, 4, 0x08060E);
            fill_rect(fb, cx + 1, cy - 2, 5, 4, 0x08060E);
            fill_rect(fb, cx - 6, cy - 2, 12, 1, col);
            draw_line(fb, cx - 5, cy, cx - 3, cy - 1, 1, 0xFFFFFF);
            draw_line(fb, cx + 2, cy, cx + 4, cy - 1, 1, 0xFFFFFF);
        }
        ItemId::GildedFrost => {
            fill_circle(fb, cx, cy, 5, col);
            fill_circle(fb, cx, cy, 2, 0xFFF7C2);
        }
        ItemId::SpireKeystone => {
            fill_triangle(fb, cx, cy - 6, cx - 5, cy + 4, cx + 5, cy + 4, col);
            fill_circle(fb, cx, cy + 1, 2, 0xFFFFFF);
        }
    }
}

/// Crisp 960×540 gothic silver-gold coin emblem at `(cx, cy)`.
pub fn draw_coin_icon(fb: &mut [u32], cx: i32, cy: i32, tick: u32) {
    let phase = (tick / 7) % 4;
    let rx = if phase == 2 { 3 } else { 6 };
    fill_circle(fb, cx, cy, rx + 1, 0x0B0812);
    fill_rect(fb, cx - rx + 1, cy - 5, (rx - 1).max(1) * 2, 10, 0xE6B44C);
    if rx > 3 {
        fill_rect(fb, cx - 1, cy - 3, 2, 6, 0xFFF5B8);
    }
}
