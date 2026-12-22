//! 8 bespoke physical Relics designed for THE CUBE (`480×270` crisp 10×10 icons).

use crate::font::{fill_rect, put_px, stroke_rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    RimeHeart,
    QuicksilverGlaze,
    IroncladRime,
    BellClapper,
    GlacierCore,
    MirrorShades,
    GildedFrost,
    SpireKeystone,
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
            ItemId::RimeHeart => "+2 Max Frost Vessel & heal",
            ItemId::QuicksilverGlaze => "2x Air-Launch + faster slide",
            ItemId::IroncladRime => "+2 Frost Armor at Font",
            ItemId::BellClapper => "Bell/Wisp bounces pulse wave",
            ItemId::GlacierCore => "+1 Tackle & Launch dmg",
            ItemId::MirrorShades => "Slide-parry shots: 4 dmg & +1 Armor",
            ItemId::GildedFrost => "2x Gold from coffers & foes",
            ItemId::SpireKeystone => "Act I Keystone: +1 dmg & speed",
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

pub fn draw_item_icon(fb: &mut [u32], x: i32, y: i32, id: ItemId) {
    let col = id.color();
    fill_rect(fb, x, y, 10, 10, 0x101321);
    stroke_rect(fb, x, y, 10, 10, col);
    match id {
        ItemId::RimeHeart => {
            fill_rect(fb, x + 2, y + 3, 6, 3, col);
            fill_rect(fb, x + 3, y + 6, 4, 1, col);
            put_px(fb, x + 4, y + 7, col);
            put_px(fb, x + 3, y + 3, 0xFFFFFF);
        }
        ItemId::QuicksilverGlaze => {
            // Swept speed droplet / wing
            fill_rect(fb, x + 2, y + 6, 5, 2, col);
            fill_rect(fb, x + 3, y + 4, 4, 2, col);
            fill_rect(fb, x + 5, y + 2, 3, 2, 0xE8FCFF);
            put_px(fb, x + 2, y + 3, col);
        }
        ItemId::IroncladRime => {
            // Heater shield silhouette
            fill_rect(fb, x + 2, y + 2, 6, 4, col);
            fill_rect(fb, x + 3, y + 6, 4, 1, col);
            fill_rect(fb, x + 4, y + 7, 2, 1, col);
            fill_rect(fb, x + 3, y + 3, 1, 3, 0xFFFFFF);
        }
        ItemId::BellClapper => {
            // Small bronze/cyan bell silhouette
            fill_rect(fb, x + 4, y + 2, 2, 1, col);
            fill_rect(fb, x + 3, y + 3, 4, 3, col);
            fill_rect(fb, x + 2, y + 6, 6, 1, col);
            put_px(fb, x + 4, y + 7, 0xFFFFFF);
            put_px(fb, x + 5, y + 7, 0xFFFFFF);
        }
        ItemId::GlacierCore => {
            // Faceted crystal diamond
            put_px(fb, x + 4, y + 2, 0xFFFFFF);
            put_px(fb, x + 5, y + 2, col);
            fill_rect(fb, x + 3, y + 3, 4, 2, col);
            fill_rect(fb, x + 2, y + 4, 6, 2, col);
            fill_rect(fb, x + 3, y + 6, 4, 1, col);
            put_px(fb, x + 4, y + 7, col);
            put_px(fb, x + 4, y + 4, 0xFFFFFF);
        }
        ItemId::MirrorShades => {
            fill_rect(fb, x + 1, y + 4, 3, 2, 0x0A0812);
            fill_rect(fb, x + 6, y + 4, 3, 2, 0x0A0812);
            fill_rect(fb, x + 1, y + 3, 8, 1, col);
        }
        ItemId::GildedFrost => {
            // Gleaming gold coin-star
            fill_rect(fb, x + 3, y + 2, 4, 6, col);
            fill_rect(fb, x + 2, y + 3, 6, 4, col);
            fill_rect(fb, x + 4, y + 3, 2, 4, 0xFFF7B8);
            put_px(fb, x + 3, y + 3, 0xFFFFFF);
        }
        ItemId::SpireKeystone => {
            fill_rect(fb, x + 4, y + 2, 2, 6, col);
            fill_rect(fb, x + 2, y + 4, 6, 3, col);
            put_px(fb, x + 4, y + 4, 0xFFFFFF);
        }
    }
}

pub fn draw_coin_icon(fb: &mut [u32], cx: i32, cy: i32, tick: u32) {
    let narrow = (tick / 8) % 4 == 2;
    let w = if narrow { 3 } else { 7 };
    fill_rect(fb, cx - w / 2 - 1, cy - 4, w + 2, 9, 0x1A1008);
    fill_rect(fb, cx - w / 2, cy - 3, w, 7, 0xFFC933);
    if !narrow {
        fill_rect(fb, cx - 1, cy - 2, 2, 5, 0xFFF5A8);
        put_px(fb, cx, cy, 0xE68A17);
    }
}
