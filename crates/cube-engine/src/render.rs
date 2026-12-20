//! `960×540` Illustrated Ink-Silhouette Gothic renderer & Filigree UI for THE CUBE (*Hollow Knight* / *Ender Lilies*):
//! - Sub-pixel smooth `2x` world-to-canvas camera transform
//! - Organic ink-void masonry, arched wrought-iron bridges, foreground `1.28x` silhouettes,
//!   and pre-baked LUT vignette
//! - Mixed-case proportional gothic typography, ornamental filigree dividers, crystalline
//!   Frost Vessel HUD, 25-room Ashen Belfry parchment/slate World Map, and Title Screen.

use crate::art::{draw_biome_backdrop, draw_foreground_silhouettes, draw_room_tiles};
use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    stroke_rect, text_width, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{
    apply_vignette_lut, draw_filigree_divider, draw_line, draw_ring, fill_circle,
    fill_circle_alpha, fill_ellipse_alpha, fill_rounded_rect, fill_triangle, radial_glow,
};
use crate::items::{draw_coin_icon, draw_item_icon};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind};
use crate::sprites::{
    draw_ash_coffer, draw_ash_husk, draw_censer_wisp, draw_cryo_font, draw_cube_portrait,
    draw_door_emblem, draw_gate_lever, draw_kiln_brute, draw_kiln_warden, draw_merchant,
    draw_pedestal, draw_rime_barrier, draw_rune_tablet, draw_shield_acolyte, draw_tarnished_bell,
    draw_the_cube,
};
use crate::types::{Mode, Speaker, SpikeFace};
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x07060D;
const HTILE: i32 = 32;

/// Proportional mixed-case word-wrapped typewriter renderer (`scale = 2` on `960×540`).
fn draw_wrapped_typewriter(
    fb: &mut [u32],
    x: i32,
    y: i32,
    full_text: &str,
    shown_chars: usize,
    max_px_w: i32,
    col: u32,
) {
    let mut lines: Vec<String> = Vec::with_capacity(3);
    let mut cur = String::new();
    for word in full_text.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else {
            let probe = format!("{cur} {word}");
            if text_width(&probe, 2) <= max_px_w {
                cur = probe;
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }

    let mut rem = shown_chars;
    for (li, line) in lines.iter().take(2).enumerate() {
        if rem == 0 {
            break;
        }
        let n = line.chars().count();
        let take = rem.min(n);
        let slice: String = line.chars().take(take).collect();
        draw_text_shadow(fb, x, y + li as i32 * 22, &slice, col, 2);
        rem = rem.saturating_sub(n + 1);
    }
}

impl CubeGame {
    pub fn live_completion_pct(&self) -> u32 {
        let total = self.world.rooms.len().max(1) as f32;
        let vis = self.world.rooms.iter().filter(|r| r.visited).count() as f32 / total;
        let bos = if (self.world.bosses_defeated & 1) != 0 {
            1.0
        } else {
            0.0
        };
        let sp = if self.world.spikes_unlocked { 1.0 } else { 0.0 };
        let gt = (self.world.gates_open.count_ones() as f32 / 2.0).min(1.0);
        let itm = (self.world.items.len() as f32 / 4.0).min(1.0);
        ((vis * 45.0 + bos * 20.0 + sp * 15.0 + gt * 10.0 + itm * 10.0).min(100.0)).round() as u32
    }

    pub(crate) fn render_room_into_prev(&mut self) {
        let mut buf = std::mem::take(&mut self.prev_room_fb);
        if buf.len() != SCREEN_W * SCREEN_H {
            buf.resize(SCREEN_W * SCREEN_H, 0);
        }
        self.render_room_to(&mut buf);
        self.prev_room_fb = buf;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_world_door(
        &self,
        fb: &mut [u32],
        room: &WorldRoom,
        side: DoorSide,
        dest_kind: RoomKind,
        open: bool,
        gated_closed: bool,
        ox: i32,
        oy: i32,
    ) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x4D121F, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x5E4316, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            RoomKind::Shop => (0x462D57, 0xFFB042, if pulse { 0xFFE27A } else { 0xFF9F43 }),
            _ => (0x2B2742, 0x7CF3FF, if pulse { 0xE6FCFF } else { 0x62C8E8 }),
        };
        let truly_open = open && !gated_closed;

        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * HTILE + oy;
                fill_rounded_rect(fb, ox, y - 8, 34, 144, 4, INK);
                fill_rounded_rect(fb, ox, y - 4, 30, 136, 3, frame_c);
                if truly_open {
                    radial_glow(fb, ox + 18, y + 64, 52, accent_c, 36);
                    fill_rect(fb, ox, y + 4, 22, 120, 0x040308);
                    fill_rect(fb, ox + 22, y + 4, 3, 120, accent_c);
                } else if gated_closed {
                    fill_rect(fb, ox + 4, y + 4, 26, 120, 0x090811);
                    for by in (y + 12..y + 118).step_by(18) {
                        fill_rect(fb, ox + 6, by, 26, 5, 0x4E546B);
                    }
                    fill_rect(fb, ox + 24, y + 4, 7, 120, 0x747C99);
                    fill_circle(fb, ox + 27, y + 64, 5, 0xD94E4E);
                } else {
                    fill_rect(fb, ox + 8, y + 4, 14, 120, accent_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, ox + 38, y - 18, dest_kind, glow_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * HTILE - 34 + ox;
                let y = room.door_r_row as i32 * HTILE + oy;
                fill_rounded_rect(fb, x, y - 8, 34, 144, 4, INK);
                fill_rounded_rect(fb, x + 4, y - 4, 30, 136, 3, frame_c);
                if truly_open {
                    radial_glow(fb, x + 16, y + 64, 52, accent_c, 36);
                    fill_rect(fb, x + 12, y + 4, 22, 120, 0x040308);
                    fill_rect(fb, x + 9, y + 4, 3, 120, accent_c);
                } else if gated_closed {
                    fill_rect(fb, x + 4, y + 4, 26, 120, 0x090811);
                    for by in (y + 12..y + 118).step_by(18) {
                        fill_rect(fb, x + 2, by, 26, 5, 0x4E546B);
                    }
                    fill_rect(fb, x + 3, y + 4, 7, 120, 0x747C99);
                    fill_circle(fb, x + 6, y + 64, 5, 0xD94E4E);
                } else {
                    fill_rect(fb, x + 12, y + 4, 14, 120, accent_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, x - 4, y - 18, dest_kind, glow_c);
                }
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * HTILE + ox;
                fill_rounded_rect(fb, x - 8, oy, 144, 48, 4, INK);
                fill_rounded_rect(fb, x - 4, oy, 136, 44, 3, frame_c);
                if truly_open {
                    radial_glow(fb, x + 64, oy + 26, 52, accent_c, 32);
                    fill_rect(fb, x + 4, oy, 120, 36, 0x040308);
                    fill_rect(fb, x - 4, oy + 36, 136, 3, accent_c);
                } else if gated_closed {
                    fill_rect(fb, x + 4, oy + 4, 120, 36, 0x090811);
                    for bx in (x + 12..x + 118).step_by(18) {
                        fill_rect(fb, bx, oy + 4, 5, 38, 0x747C99);
                    }
                    fill_rect(fb, x + 4, oy + 36, 120, 7, 0x4E546B);
                    fill_circle(fb, x + 64, oy + 39, 5, 0xD94E4E);
                }
                if matches!(dest_kind, RoomKind::Treasure) {
                    draw_door_emblem(fb, x + 64, oy + 22, dest_kind, glow_c);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * HTILE + ox;
                let y = (room.h as i32 - 2) * HTILE + oy;
                fill_rect(fb, x - 4, y + 4, 136, 60, INK);
                fill_rect(fb, x + 4, y + 8, 120, 52, 0x040308);
                for sx in (x + 20..x + 118).step_by(22) {
                    fill_rect(fb, sx, y + 10, 4, 48, 0x201D30);
                }
                if truly_open {
                    fill_rect(fb, x + 4, y + 3, 120, 5, glow_c);
                } else if gated_closed {
                    fill_rounded_rect(fb, x - 4, y, 136, 12, 3, INK);
                    fill_rect(fb, x, y + 2, 128, 8, 0x747C99);
                    fill_circle(fb, x + 64, y + 6, 5, 0xD94E4E);
                }
            }
        }
    }

    fn door_dest_kind(&self, dx: i32, dy: i32) -> RoomKind {
        let cur = &self.world.rooms[self.world.cur_room];
        self.world
            .rooms
            .iter()
            .find(|r| r.gx == cur.gx + dx && r.gy == cur.gy + dy)
            .map(|r| r.kind)
            .unwrap_or(RoomKind::Combat)
    }

    pub(crate) fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.shake > 0 {
            (((self.world.tick as i32 * 7) % 5) - 2) * 2
        } else {
            0
        };
        let sy_off = if self.world.shake > 0 {
            (((self.world.tick as i32 * 13) % 5) - 2) * 2
        } else {
            0
        };
        let cam_xi = (self.world.cam_x * 2.0).round() as i32;
        let cam_yi = (self.world.cam_y * 2.0).round() as i32;
        let ox = sx_off - cam_xi;
        let oy = sy_off - cam_yi;
        let to_sx = |wx: f32| -> i32 { (wx * 2.0).round() as i32 + ox };
        let to_sy = |wy: f32| -> i32 { (wy * 2.0).round() as i32 + oy };

        let cur_idx = self.world.cur_room;
        let room = &self.world.rooms[cur_idx];
        let b_info = floor_biome(room.biome);

        // 1. Painterly 960×540 gothic backdrop
        draw_biome_backdrop(
            fb,
            b_info,
            room.kind,
            self.world.tick,
            self.world.cam_x,
            self.world.cam_y,
            sx_off,
            sy_off,
        );

        // 2. Wrought-iron wall sconces & warm volumetric pools
        for &(tx_w, ty_w) in &room.torches {
            let tx = tx_w * 2 + ox;
            let ty = ty_w * 2 + oy;
            let flick = ((self.world.tick as f32 * 0.32 + tx_w as f32).sin() * 4.0) as i32;
            radial_glow(
                fb,
                tx,
                ty - 8,
                92 + flick * 3,
                b_info.mote_color,
                58 + (flick.max(0) as u32 * 4),
            );
            // Wrought-iron sconce bracket
            draw_line(fb, tx, ty + 18, tx, ty + 2, 4, INK);
            fill_rounded_rect(fb, tx - 7, ty, 14, 5, 2, 0x2A2638);
            fill_ellipse_alpha(
                fb,
                tx,
                ty - 7,
                7,
                10 + flick.max(0),
                b_info.mote_color,
                245,
            );
            fill_circle(fb, tx, ty - 5, 4, 0xFFF7C2);
            fill_circle(fb, tx, ty - 5, 2, 0xFFFFFF);
        }

        // Drifting background ash / frost motes
        for m in 0..22u32 {
            let mx = ((m * 89 + room.biome * 37) % (SCREEN_W as u32 - 64)) as i32 + 32;
            let my = SCREEN_H as i32 - 32 - (((self.world.tick * 2 + m * 47) % 468) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 10.0) as i32;
            fill_circle_alpha(fb, mx + drift, my, 2, b_info.mote_color, 130);
            put_px(fb, mx + drift, my, 0xFFFFFF);
        }

        // 3. Organic Ink-Silhouette Gothic Terrain & Wrought-Iron Catwalk Bridges!
        let boss_lock = self.room_boss_locked();
        let down_gated = self.is_door_gated_closed(cur_idx, DoorSide::Down);
        draw_room_tiles(
            fb,
            room,
            b_info,
            self.world.cam_x,
            self.world.cam_y,
            sx_off,
            sy_off,
            !boss_lock && !down_gated,
            self.world.tick,
        );

        // 4. Doors & Iron Portcullis Gates
        if room.door_l {
            self.draw_world_door(
                fb,
                room,
                DoorSide::Left,
                self.door_dest_kind(-1, 0),
                !boss_lock,
                self.is_door_gated_closed(cur_idx, DoorSide::Left),
                ox,
                oy,
            );
        }
        if room.door_r {
            let r_closed = self.is_door_gated_closed(cur_idx, DoorSide::Right);
            self.draw_world_door(
                fb,
                room,
                DoorSide::Right,
                self.door_dest_kind(1, 0),
                !boss_lock,
                r_closed,
                ox,
                oy,
            );
            if r_closed
                && self.world.px > room.w as f32 * 16.0 - 76.0
                && (self.world.py - (room.door_r_row + 4) as f32 * 16.0).abs() < 48.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(
                    fb,
                    room.w as i32 * HTILE - 138 + ox,
                    room.door_r_row as i32 * HTILE - 26 + oy,
                    "Locked from other side",
                    0xFF9EA8,
                    2,
                );
            }
        }
        if room.door_u {
            self.draw_world_door(
                fb,
                room,
                DoorSide::Up,
                self.door_dest_kind(0, -1),
                !boss_lock,
                self.is_door_gated_closed(cur_idx, DoorSide::Up),
                ox,
                oy,
            );
        }
        if room.door_d {
            self.draw_world_door(
                fb,
                room,
                DoorSide::Down,
                self.door_dest_kind(0, 1),
                !boss_lock,
                down_gated,
                ox,
                oy,
            );
        }

        // 5. Cryo Font, Levers, Memorial Steles & Pilgrim Merchant
        if let Some((shx, shy)) = room.shrine {
            draw_cryo_font(fb, to_sx(shx), to_sy(shy), self.world.tick);
            if (self.world.px - shx).abs() < 40.0
                && (self.world.py - shy).abs() < 46.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(
                    fb,
                    to_sx(shx),
                    to_sy(shy) - 102,
                    "Up: Rest at Cryo Font",
                    0xA8F4FF,
                    2,
                );
            }
        }
        for lv in &room.levers {
            let pulled = (self.world.gates_open & (1u8 << lv.flag_id)) != 0;
            draw_gate_lever(fb, to_sx(lv.x), to_sy(lv.y), pulled);
            if !pulled
                && (self.world.px - lv.x).abs() < 34.0
                && (self.world.py - lv.y).abs() < 40.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(
                    fb,
                    to_sx(lv.x),
                    to_sy(lv.y) - 74,
                    "Strike Lever",
                    0xFFE27A,
                    2,
                );
            }
        }
        for tab in &room.tablets {
            let near = (self.world.px - tab.x).abs() < 30.0
                && (self.world.py - tab.y).abs() < 40.0
                && self.world.dialogue.is_none();
            draw_rune_tablet(fb, to_sx(tab.x), to_sy(tab.y), near, self.world.tick);
        }
        if let Some((mx, my)) = room.merchant {
            draw_merchant(fb, to_sx(mx), to_sy(my), self.world.tick);
            if (self.world.px - mx).abs() < 30.0
                && (self.world.py - my).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(
                    fb,
                    to_sx(mx),
                    to_sy(my) - 134,
                    "Up: Speak",
                    0xFFE27A,
                    2,
                );
            }
        }

        // 6. Quiet diegetic onboarding prompts (mixed-case, vanish once used!)
        if room.id == 0 && self.world.dialogue.is_none() {
            if (self.world.seen_flags & (1 << 12)) == 0 {
                draw_text_centered(
                    fb,
                    to_sx(145.0),
                    to_sy(192.0),
                    "Move  ·  Double-Tap to Ice-Skate",
                    0xB8F4FF,
                    2,
                );
            } else if (self.world.seen_flags & (1 << 13)) == 0 {
                draw_text_centered(
                    fb,
                    to_sx(230.0),
                    to_sy(164.0),
                    "Z / Space: Jump",
                    0xB8F4FF,
                    2,
                );
            }
        } else if room.id == 1
            && (self.world.seen_flags & (1 << 14)) == 0
            && self.world.px > 210.0
            && self.world.dialogue.is_none()
        {
            draw_text_centered(
                fb,
                to_sx(316.0),
                to_sy(192.0),
                "Tap X / Click: Tackle   ·   Hold: Aim",
                0xFFE27A,
                2,
            );
        }

        // 7. Tarnished Bells & Iron-Rime Barriers
        for b in &room.bumpers {
            draw_tarnished_bell(
                fb,
                to_sx(b.x),
                to_sy(b.y),
                (b.r * 2.0) as i32,
                b.hit_flash,
                self.world.tick,
            );
        }
        for bar in &room.barriers {
            if !bar.broken {
                draw_rime_barrier(
                    fb,
                    to_sx(bar.x),
                    to_sy(bar.y),
                    (bar.w * 2.0) as i32,
                    (bar.h * 2.0) as i32,
                    bar.shake,
                    self.world.tick,
                );
            }
        }

        // 8. Ash Coffers & Relic Pedestals
        for u in &room.urns {
            if !u.broken {
                draw_ash_coffer(fb, to_sx(u.x), to_sy(u.y));
            }
        }
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(
                    fb,
                    to_sx(p.x),
                    to_sy(p.y),
                    p.kind,
                    p.price,
                    self.world.gold,
                    self.world.tick,
                );
                if (self.world.px - p.x).abs() < 28.0
                    && (self.world.py - p.y).abs() < 46.0
                    && self.world.dialogue.is_none()
                {
                    let (label, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.color()),
                        PedestalKind::SoulOrb => ("Frost Armor", 0x5CEBFF),
                        PedestalKind::HeartPotion => ("Frost Vessel", 0xFF5A8A),
                    };
                    draw_text_centered(fb, to_sx(p.x), to_sy(p.y) - 122, label, lcol, 2);
                    let pr = if p.price > 0 {
                        if self.world.gold >= p.price {
                            "Up: Purchase"
                        } else {
                            "Need Gold"
                        }
                    } else {
                        "Up: Claim Relic"
                    };
                    draw_text_centered(fb, to_sx(p.x), to_sy(p.y) - 144, pr, 0xFFF2A6, 2);
                }
            }
        }

        // 9. Afterimages & Gold Coins
        for &(ax, ay, life, col) in &self.world.afterimages {
            fill_rect_alpha(
                fb,
                to_sx(ax) - 18,
                to_sy(ay) - 44,
                36,
                40,
                col,
                life as u32 * 15,
            );
        }
        for pk in &self.world.pickups {
            let x = to_sx(pk.x);
            let y = to_sy(pk.y) - 10;
            radial_glow(fb, x, y, 16, 0xFFD23F, 48);
            draw_coin_icon(fb, x, y, self.world.tick);
        }

        // 10. Illustrated Gothic Bestiary
        for e in &self.world.enemies {
            if !e.alive {
                continue;
            }
            let ex = to_sx(e.x);
            let ey = to_sy(e.y);
            let hurt = e.hurt_flash > 0;
            match e.kind {
                EnemyKind::AshHusk => {
                    draw_ash_husk(fb, ex, ey, e.facing_right, hurt, self.world.tick)
                }
                EnemyKind::CenserWisp => draw_censer_wisp(fb, ex, ey, hurt, self.world.tick),
                EnemyKind::ShieldAcolyte => draw_shield_acolyte(
                    fb,
                    ex,
                    ey,
                    e.facing_right,
                    hurt,
                    e.telegraph,
                    self.world.tick,
                ),
                EnemyKind::KilnBrute => {
                    draw_kiln_brute(fb, ex, ey, hurt, e.telegraph, self.world.tick)
                }
                EnemyKind::KilnWarden => draw_kiln_warden(
                    fb,
                    ex,
                    ey,
                    hurt,
                    e.telegraph || e.stagger > 0,
                    self.world.tick,
                ),
            }
            if e.kind != EnemyKind::KilnWarden && e.hp < e.max_hp {
                let bw = 32;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                let bar_y = match e.kind {
                    EnemyKind::KilnBrute => ey - 72,
                    EnemyKind::ShieldAcolyte => ey - 66,
                    EnemyKind::CenserWisp => ey - 40,
                    _ => ey - 34,
                };
                fill_rounded_rect(fb, ex - 16, bar_y, bw, 5, 2, INK);
                fill_rect(fb, ex - 14, bar_y + 1, (fw - 4).max(2), 3, 0xFF5A6E);
            }
        }

        // 11. Glowing Projectiles
        for pr in &self.world.projectiles {
            let x = to_sx(pr.x);
            let y = to_sy(pr.y);
            let r = pr.size.max(4);
            draw_line(
                fb,
                x - (pr.vx * 3.8) as i32,
                y - (pr.vy * 3.8) as i32,
                x,
                y,
                2,
                pr.color,
            );
            radial_glow(fb, x, y, r + 14, pr.color, 68);
            fill_circle(fb, x, y, r + 2, INK);
            fill_circle(fb, x, y, r, pr.color);
            fill_circle(fb, x - 2, y - 2, 2, 0xFFFFFF);
        }

        // 12. Bullet-Time Midnight Dim + High-Res Trajectory Ray
        if self.world.aiming && self.world.mode == Mode::Playing {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x050717, 134);
            for b in &room.bumpers {
                draw_tarnished_bell(
                    fb,
                    to_sx(b.x),
                    to_sy(b.y),
                    (b.r * 2.0) as i32,
                    b.hit_flash,
                    self.world.tick,
                );
            }
            let (pts, bounce_pt) = self.simulate_aim_preview();
            for (i, &(px, py, post)) in pts.iter().enumerate() {
                let col = if post { 0xFFD23F } else { 0xA8F4FF };
                let r = if i % 2 == 0 { 4 } else { 2 };
                fill_circle_alpha(
                    fb,
                    to_sx(px),
                    to_sy(py),
                    r,
                    col,
                    if post { 245 } else { 225 },
                );
            }
            if let Some((bx, by)) = bounce_pt {
                let marker_c = if self.world.spikes_out {
                    0xB8F8FF
                } else {
                    0xFFD23F
                };
                let (sx_b, sy_b) = (to_sx(bx), to_sy(by));
                draw_ring(fb, sx_b, sy_b, 14, 2, marker_c, 240);
                if self.world.spikes_out {
                    draw_line(fb, sx_b - 6, sy_b - 6, sx_b + 6, sy_b + 6, 2, 0xFFFFFF);
                    draw_line(fb, sx_b + 6, sy_b - 6, sx_b - 6, sy_b + 6, 2, 0xFFFFFF);
                }
            }
        }

        // 13. THE CUBE (`960×540` with Skate Lean & Single-Face Triangular Frost Spikes!)
        if self.world.mode != Mode::Dead {
            draw_the_cube(
                fb,
                to_sx(self.world.px),
                to_sy(self.world.py),
                self.world.facing_right,
                self.world.on_ground,
                self.world.skating,
                self.world.slide_timer > 0 || self.world.aiming,
                self.world.is_heavy_launch || self.world.aiming,
                self.world.spikes_out,
                self.world.spike_face,
                self.world.hurt_timer > 0 && (self.world.tick & 2) == 0,
                self.world.squash,
                if self.world.aiming {
                    8
                } else {
                    self.world.shade_glint
                },
                self.world.tick,
            );
        }

        // 14. Particles, shockwaves & damage numbers
        for pt in &self.world.particles {
            let x = to_sx(pt.x);
            let y = to_sy(pt.y);
            fill_circle_alpha(fb, x, y, pt.size, pt.color, 225);
        }
        for &(swx, swy, life, col) in &self.world.shockwaves {
            let r = ((24 - life as i32).max(4) + 2) * 2;
            draw_ring(
                fb,
                to_sx(swx),
                to_sy(swy),
                r,
                3,
                col,
                (life as u32 * 18).min(215),
            );
        }
        for d in &self.world.dmg_pops {
            draw_text_centered(fb, to_sx(d.x), to_sy(d.y), &d.text, d.color, 2);
        }

        // 15. Foreground `1.28x` Parallax Ink Silhouettes + Pre-Baked LUT Vignette!
        draw_foreground_silhouettes(fb, b_info, self.world.cam_x, self.world.tick);
        apply_vignette_lut(fb, &self.vignette_lut, 0x04030A);
    }

    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32) {
        let bw = 520;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 44;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_gothic_header(fb, SCREEN_W as i32 / 2, y0 - 26, name, 0xFFF2D6, 2, 4);
        draw_filigree_divider(fb, SCREEN_W as i32 / 2, y0 - 6, 276, 0xC9A459);
        fill_rounded_rect(fb, x0 - 6, y0 - 2, bw + 12, 16, 4, 0x06040C);
        stroke_rect(fb, x0 - 3, y0, bw + 6, 12, 0xC9A459);
        if fill_w > 0 {
            fill_rect(
                fb,
                x0,
                y0 + 2,
                fill_w,
                8,
                if hp <= max_hp / 2 { 0xFF3E4D } else { 0xC93845 },
            );
            fill_rect(fb, x0, y0 + 2, fill_w, 2, 0xFFF2C2);
        }
    }

    pub fn render(&mut self) {
        let mut cur_buf = std::mem::take(&mut self.cur_room_fb);
        if cur_buf.len() != SCREEN_W * SCREEN_H {
            cur_buf.resize(SCREEN_W * SCREEN_H, 0);
        }
        self.render_room_to(&mut cur_buf);

        if let Some(ref tr) = self.transition {
            let p = (tr.frame as f32) / (TRANS_FRAMES as f32);
            let ease = 1.0 - (1.0 - p) * (1.0 - p);
            let off_x = (tr.dx as f32 * SCREEN_W as f32 * ease) as i32;
            let off_y = (tr.dy as f32 * SCREEN_H as f32 * ease) as i32;
            for y in 0..SCREEN_H as i32 {
                for x in 0..SCREEN_W as i32 {
                    let dst = (y as usize) * SCREEN_W + (x as usize);
                    let px_old = x + off_x;
                    let py_old = y + off_y;
                    if (0..SCREEN_W as i32).contains(&px_old)
                        && (0..SCREEN_H as i32).contains(&py_old)
                    {
                        self.fb[dst] =
                            self.prev_room_fb[(py_old as usize) * SCREEN_W + (px_old as usize)];
                    } else {
                        let px_new = (x + off_x - tr.dx * SCREEN_W as i32)
                            .clamp(0, SCREEN_W as i32 - 1);
                        let py_new = (y + off_y - tr.dy * SCREEN_H as i32)
                            .clamp(0, SCREEN_H as i32 - 1);
                        self.fb[dst] = cur_buf[(py_new as usize) * SCREEN_W + (px_new as usize)];
                    }
                }
            }
        } else {
            self.fb.copy_from_slice(&cur_buf);
        }
        self.cur_room_fb = cur_buf;

        if matches!(self.world.mode, Mode::Title | Mode::ConfirmOverwrite) {
            let mut t_fb = vec![0u32; SCREEN_W * SCREEN_H];
            self.render_title_screen(&mut t_fb);
            if self.world.fade_alpha > 0 {
                fill_rect_alpha(
                    &mut t_fb,
                    0,
                    0,
                    SCREEN_W as i32,
                    SCREEN_H as i32,
                    0x040308,
                    self.world.fade_alpha as u32,
                );
            }
            self.fb = t_fb;
            return;
        }
        if self.world.mode == Mode::Paused {
            let mut copy = self.fb.clone();
            self.render_pause_map(&mut copy);
            self.fb = copy;
            return;
        }
        if self.world.mode == Mode::PauseMenu {
            let mut copy = self.fb.clone();
            self.render_pause_menu(&mut copy);
            self.fb = copy;
            return;
        }
        if self.world.mode == Mode::StatsView {
            let mut copy = self.fb.clone();
            self.render_stats_view(&mut copy);
            self.fb = copy;
            return;
        }

        // --- Filigree Hollow-Knight-Style Corner HUD (`960×540`) ---
        let live_pct = self.live_completion_pct();
        let fb = &mut self.fb;

        // Ornamental frost crest & faceted diamond HP vessels
        fill_circle(fb, 26, 28, 12, INK);
        draw_ring(fb, 26, 28, 11, 2, 0x8BA3C7, 210);
        let air_ready = self.world.on_ground
            || self.world.clinging_wall != 0
            || self.world.air_launches_left > 0;
        fill_circle(fb, 26, 28, 6, if air_ready { 0x7CF3FF } else { 0x222638 });
        if air_ready {
            fill_circle(fb, 24, 26, 2, 0xFFFFFF);
        }

        let mut hx = 52;
        for i in 0..self.world.stats.max_hp.min(12) {
            let filled = i < self.world.hp;
            fill_triangle(fb, hx, 18, hx - 8, 28, hx + 8, 28, INK);
            fill_triangle(fb, hx, 38, hx - 8, 28, hx + 8, 28, INK);
            let col = if filled { 0x4EC8FF } else { 0x1A1D2E };
            fill_triangle(fb, hx, 20, hx - 6, 28, hx + 6, 28, col);
            fill_triangle(
                fb,
                hx,
                36,
                hx - 6,
                28,
                hx + 6,
                28,
                if filled { 0x2885C4 } else { 0x141624 },
            );
            if filled {
                fill_triangle(fb, hx, 21, hx - 4, 27, hx, 27, 0xE0FCFF);
            }
            hx += 21;
        }
        // Golden/Silver Frost Armor pips
        for _ in 0..self.world.soul_hp.min(6) {
            fill_circle(fb, hx, 28, 8, INK);
            fill_circle(fb, hx, 28, 6, 0xFFD257);
            fill_circle(fb, hx - 2, 26, 2, 0xFFFFFF);
            hx += 20;
        }

        draw_coin_icon(fb, 52, 54, self.world.tick);
        draw_text_shadow(fb, 66, 46, &format!("{}", self.world.gold), 0xFFE27A, 2);

        if self.world.skating {
            draw_text_shadow(fb, 126, 46, "Skating", 0x9DEFFF, 2);
        } else if self.world.spikes_unlocked {
            let scol = if self.world.spikes_out {
                0xFFFFFF
            } else {
                0x6E859E
            };
            draw_text_shadow(
                fb,
                126,
                46,
                if self.world.spikes_out {
                    "Spikes Active"
                } else {
                    "C: Spikes"
                },
                scol,
                2,
            );
        }

        // Top-right Gothic Slate Corner Radar
        let cur_r = &self.world.rooms[self.world.cur_room];
        let mm_x0 = SCREEN_W as i32 - 126;
        let mm_y0 = 16;
        fill_rounded_rect(fb, mm_x0, mm_y0, 110, 68, 6, 0x06050D);
        stroke_rect(fb, mm_x0 + 2, mm_y0 + 2, 106, 64, 0x453E63);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let dx = r.gx - cur_r.gx;
            let dy = r.gy - cur_r.gy;
            if dx.abs() > 3 || dy.abs() > 2 {
                continue;
            }
            let rx = mm_x0 + 49 + dx * 14;
            let ry = mm_y0 + 30 + dy * 12;
            let col = if ri == self.world.cur_room {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF5A5A
            } else if r.shrine.is_some() {
                0x57E37A
            } else if r.merchant.is_some() {
                0xFFB042
            } else if r.kind == RoomKind::Treasure {
                0xFFE26A
            } else {
                0x4FA8CC
            };
            fill_rect(fb, rx, ry, 12, 8, col);
        }

        // Boss HP Bar
        if self.world.boss_drop_timer == 0
            && self.world.dialogue.is_none()
            && self.world.mode == Mode::Playing
        {
            let room = &self.world.rooms[self.world.cur_room];
            if let Some(boss) = self
                .world
                .enemies
                .iter()
                .find(|e| e.alive && e.kind == EnemyKind::KilnWarden)
            {
                Self::draw_boss_bar_bottom(fb, room.boss_name, boss.hp, boss.max_hp);
            }
        }

        if self.world.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            draw_gothic_header(
                fb,
                SCREEN_W as i32 / 2,
                26,
                r.name,
                floor_biome(r.biome).mote_color,
                2,
                4,
            );
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.banner {
            fill_rect_alpha(fb, 200, 96, 560, 70, 0x07050F, 225);
            draw_filigree_divider(fb, 480, 96, 260, col);
            draw_filigree_divider(fb, 480, 166, 260, col);
            draw_gothic_header(fb, 480, 108, t1, col, 2, 3);
            draw_text_centered(fb, 480, 136, t2, 0xECFCFF, 2);
        }
        if let Some((biome_id, frames_left)) = self.world.biome_card {
            let elapsed = 165u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 {
                (elapsed as u32 * 235) / 24
            } else if frames_left < 36 {
                (frames_left as u32 * 235) / 36
            } else {
                235
            };
            let b = floor_biome(biome_id);
            let cy = 180;
            fill_rect_alpha(fb, 0, cy - 54, SCREEN_W as i32, 112, 0x05040A, alpha / 2);
            if alpha > 80 {
                draw_filigree_divider(fb, 480, cy - 38, 310, b.mote_color);
                draw_gothic_header(fb, 480, cy - 18, b.name, 0xF4F8FF, 4, 8);
                draw_text_centered(fb, 480, cy + 24, b.sub, b.mote_color, 2);
                draw_filigree_divider(fb, 480, cy + 50, 310, b.mote_color);
            }
        }

        // Mixed-Case Proportional Dialogue Box (docked cleanly at top when characters stand on floor!)
        if let Some(ref dlg) = self.world.dialogue {
            let player_screen_y = (self.world.py - self.world.cam_y) * 2.0;
            let by = if player_screen_y > 320.0 {
                88
            } else {
                SCREEN_H as i32 - 118
            };
            let is_stele = dlg.speaker == Speaker::Tablet && dlg.page_idx == 0;
            let border_c = if is_stele { 0x9C8EC4 } else { 0x7CF3FF };
            fill_rect_alpha(fb, 76, by, 808, 98, 0x06050D, 240);
            draw_filigree_divider(fb, 480, by, 390, border_c);
            draw_filigree_divider(fb, 480, by + 98, 390, border_c);

            if is_stele {
                draw_gothic_header(fb, 480, by + 12, "CARVED MEMORIAL STELE", 0xC8B8E8, 2, 4);
                draw_wrapped_typewriter(
                    fb,
                    108,
                    by + 40,
                    dlg.current_text(),
                    dlg.char_idx,
                    744,
                    0xDCE6F7,
                );
            } else {
                let rising = dlg.current_text().contains('?');
                draw_cube_portrait(fb, 98, by + 20, rising);
                let lbl = match dlg.speaker {
                    Speaker::Merchant => "Pilgrim Merchant",
                    _ => "The Cube",
                };
                draw_text_shadow(fb, 174, by + 14, lbl, 0x7CF3FF, 2);
                draw_wrapped_typewriter(
                    fb,
                    174,
                    by + 40,
                    dlg.current_text(),
                    dlg.char_idx,
                    684,
                    0xFFF7E6,
                );
            }
            if dlg.is_page_done() && (self.world.tick / 14) % 2 == 0 {
                draw_text_shadow(fb, 796, by + 70, "Z / OK >", 0xFFD257, 2);
            }
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06030A, 195);
                draw_filigree_divider(fb, 480, 186, 260, 0x7CF3FF);
                draw_gothic_header(fb, 480, 206, "MELTED?", 0x9DEFFF, 4, 8);
                draw_text_centered(
                    fb,
                    480,
                    262,
                    "Um... The Cube turned into a puddle, uh, yeah?",
                    0xFFE27A,
                    2,
                );
                draw_text_centered(
                    fb,
                    480,
                    300,
                    "Press Enter or Z to reform at the Cryo Sanctuary",
                    0x7CF3FF,
                    2,
                );
                draw_filigree_divider(fb, 480, 336, 260, 0x7CF3FF);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 210);
                draw_filigree_divider(fb, 480, 140, 320, 0x7CF3FF);
                draw_gothic_header(fb, 480, 162, "ACT I COMPLETE", 0xA8F4FF, 4, 8);
                let secs = self.world.run_ticks / 60;
                draw_text_centered(
                    fb,
                    480,
                    224,
                    &format!(
                        "The Ashen Belfry   ·   {}% Explored   ·   Time {}:{:02}",
                        live_pct,
                        secs / 60,
                        secs % 60
                    ),
                    0xFFF2A6,
                    2,
                );
                draw_text_centered(
                    fb,
                    480,
                    262,
                    "Um... The Cube cooled down Kiln One, uh, yeah?",
                    0x7CF3FF,
                    2,
                );
                draw_text_centered(
                    fb,
                    480,
                    316,
                    "Enter / Z: Keep Exploring Belfry     |     Up: New Journey",
                    0xECFCFF,
                    2,
                );
                draw_filigree_divider(fb, 480, 360, 320, 0x7CF3FF);
            }
            _ => {}
        }

        if self.world.fade_alpha > 0 {
            fill_rect_alpha(
                fb,
                0,
                0,
                SCREEN_W as i32,
                SCREEN_H as i32,
                0x040308,
                self.world.fade_alpha as u32,
            );
        }
    }

    fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06050D, 238);
        stroke_rect(fb, 36, 24, 888, 492, 0x4E5A78);
        draw_gothic_header(fb, 250, 42, "THE ASHEN BELFRY", 0xA8F4FF, 3, 5);
        let secs = self.world.run_ticks / 60;
        let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
        draw_text_shadow(
            fb,
            524,
            48,
            &format!(
                "{}/{} Rooms   ·   {}%   ·   {}:{:02}",
                visited_cnt,
                self.world.rooms.len(),
                self.live_completion_pct(),
                secs / 60,
                secs % 60
            ),
            0xFFE27A,
            2,
        );
        draw_filigree_divider(fb, 480, 82, 410, 0x5E6E94);

        // Crisp 7×6 high-res map grid (`gx in -3..=3`, `gy in -2..=3`)
        let (ox, oy, sx, sy, cw, ch) = (446, 196, 92, 48, 68, 32);
        for (i, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let rx = ox + r.gx * sx;
            let ry = oy + r.gy * sy;
            if r.door_r {
                let g_closed = self.is_door_gated_closed(i, DoorSide::Right);
                fill_rect(
                    fb,
                    rx + cw,
                    ry + 12,
                    sx - cw,
                    8,
                    if g_closed { 0xD94E4E } else { 0x7A7499 },
                );
            }
            if r.door_d {
                let g_closed = self.is_door_gated_closed(i, DoorSide::Down);
                fill_rect(
                    fb,
                    rx + 30,
                    ry + ch,
                    8,
                    sy - ch,
                    if g_closed { 0xD94E4E } else { 0x7A7499 },
                );
            }
            let col = if r.kind == RoomKind::Boss {
                0x7A2136
            } else if r.shrine.is_some() {
                0x1D5C5C
            } else if r.merchant.is_some() {
                0x593B6B
            } else if r.kind == RoomKind::Treasure {
                0x6B5720
            } else {
                match r.biome {
                    1 => 0x294163,
                    2 => 0x343052,
                    3 => 0x2A3645,
                    4 => 0x542428,
                    _ => 0x3B4473,
                }
            };
            fill_rounded_rect(fb, rx, ry, cw, ch, 4, col);
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 {
                0xFFFFFF
            } else {
                0x7CF3FF
            };
            stroke_rect(fb, rx, ry, cw, ch, border);
            if r.shrine.is_some() {
                draw_text_centered(fb, rx + cw / 2, ry + 8, "S", 0xB8FFCA, 2);
            } else if r.merchant.is_some() {
                draw_text_centered(fb, rx + cw / 2, ry + 8, "M", 0xFFE27A, 2);
            } else if r.kind == RoomKind::Boss {
                draw_text_centered(fb, rx + cw / 2, ry + 8, "B", 0xFF9EA8, 2);
            } else if r.id == 24 {
                draw_text_centered(fb, rx + cw / 2, ry + 8, "^", 0xFFFFFF, 2);
            } else if r.kind == RoomKind::Treasure {
                draw_text_centered(fb, rx + cw / 2, ry + 8, "R", 0xFFD23F, 2);
            }
        }

        draw_filigree_divider(fb, 480, 416, 410, 0x454E6B);
        draw_text_centered(
            fb,
            480,
            432,
            "S: Cryo Sanctuary    M: Merchant    B: First Kiln    R: Relic    ^: High Spire",
            0xB8C6DB,
            2,
        );
        let cur = &self.world.rooms[self.world.cur_room];
        draw_text_centered(
            fb,
            480,
            458,
            &format!("Current Chamber: {}  ({})", cur.name, floor_biome(cur.biome).name),
            0x7CF3FF,
            2,
        );
        draw_text_centered(
            fb,
            480,
            484,
            "X / Enter: Pause Menu       Tab / Select: Resume",
            0x8F89AD,
            2,
        );
    }

    fn render_title_screen(&self, fb: &mut [u32]) {
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 330 {
                (7 + t / 20, 10 + t / 26, 25 + t / 16)
            } else {
                let h = t - 330;
                (23 + h / 6, 15 + h / 12, 36 - (h / 10).min(18))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W]
                .fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
        for s in 0..84u32 {
            let sx = ((s * 193 + 47) % (SCREEN_W as u32 - 16)) as i32 + 8;
            let sy = ((s * 107 + 23) % 290) as i32 + 8;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            if blink {
                fill_circle(fb, sx, sy, 2, 0xE6FCFF);
            } else {
                put_px(
                    fb,
                    sx,
                    sy,
                    if s % 3 == 0 { 0x7CF3FF } else { 0x5E5887 },
                );
            }
        }
        let (mx, my) = (676, 162);
        radial_glow(fb, mx, my, 172, 0x5CEBFF, 38);
        radial_glow(fb, mx, my, 104, 0xC8F8FF, 58);
        fill_circle(fb, mx, my, 58, 0xEFFBFF);
        fill_circle_alpha(fb, mx - 16, my - 12, 12, 0xB8DCEB, 170);
        fill_circle_alpha(fb, mx + 20, my + 14, 10, 0xB8DCEB, 150);

        for x in 0..SCREEN_W as i32 {
            let ridge = 376
                + ((x as f32 * 0.009).sin() * 26.0) as i32
                + ((x as f32 * 0.022).cos() * 12.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x110E21);
        }
        // Soaring inked gothic cathedral silhouettes smoking with ember light
        for &(tx, th, w) in &[(536, 168, 42), (756, 286, 52), (854, 210, 56)] {
            fill_rect(fb, tx, 456 - th, w, th, 0x0B0816);
            fill_triangle(
                fb,
                tx - 6,
                456 - th,
                tx + w + 6,
                456 - th,
                tx + w / 2,
                456 - th - 64,
                0x0B0816,
            );
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 {
                0xFFD257
            } else {
                0xE05A24
            };
            fill_rounded_rect(fb, tx + w / 2 - 4, 456 - th + 32, 8, 26, 4, wcol);
            radial_glow(fb, tx + w / 2, 456 - th + 44, 34, 0xFF8838, 44);
        }

        // Foreground cliff terrace + warm braziers + THE CUBE!
        fill_rect(fb, 0, 448, SCREEN_W as i32, 92, 0x08070F);
        fill_rect(fb, 0, 448, SCREEN_W as i32, 4, 0x4E5A7D);
        for &fx in &[588, 824] {
            let fl = ((self.world.tick as f32 * 0.3 + fx as f32).sin() * 4.0) as i32;
            radial_glow(fb, fx, 412, 88 + fl * 3, 0xFF8838, 66);
            fill_rounded_rect(fb, fx - 12, 428, 24, 20, 3, 0x241E33);
            fill_ellipse_alpha(fb, fx, 418, 10, 12 + fl.max(0), 0xFF7B29, 250);
            fill_circle(fb, fx, 420, 5, 0xFFF7B8);
        }

        draw_the_cube(
            fb,
            706,
            448,
            false,
            true,
            false,
            false,
            false,
            false,
            SpikeFace::Left,
            false,
            0.0,
            if (self.world.tick / 35) % 4 == 0 { 8 } else { 0 },
            self.world.tick,
        );

        // Dramatic Gothic Crest Title
        radial_glow(fb, 224, 134, 160, 0x5CEBFF, 30);
        draw_gothic_header(fb, 224, 72, "THE", 0x9DEFFF, 4, 14);
        draw_gothic_header(fb, 224, 122, "CUBE", 0xFFFFFF, 7, 16);
        draw_filigree_divider(fb, 224, 202, 164, 0x7CF3FF);
        draw_text_centered(fb, 224, 218, "Act I: The Ashen Belfry", 0xE8C89B, 2);

        let labels: &[&str] = if self.meta.has_save {
            &["Continue Journey", "New Journey", "Controls", "Exit"]
        } else {
            &["Begin Journey", "Controls", "Exit"]
        };
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.title_cursor;
            let y = 282 + i as i32 * 38;
            if sel {
                fill_rect_alpha(fb, 86, y - 6, 276, 30, 0x7CF3FF, 42);
                draw_filigree_divider(fb, 224, y + 24, 120, 0x7CF3FF);
                radial_glow(fb, 224, y + 9, 44, 0x7CF3FF, 32);
            }
            draw_text_centered(
                fb,
                224,
                y,
                lbl,
                if sel { 0xFFFFFF } else { 0x9490B2 },
                2,
            );
        }

        if self.meta.has_save {
            draw_text_centered(
                fb,
                224,
                486,
                &format!(
                    "Cryo Sanctuary Bound   ·   {}% Explored",
                    self.meta.completion_pct(self.world.rooms.len())
                ),
                0x7CF3FF,
                2,
            );
        } else {
            draw_text_centered(
                fb,
                224,
                486,
                "Up / Down: Select     Enter / Z: Confirm",
                0x8F89AD,
                2,
            );
        }

        if self.world.show_controls {
            fill_rect_alpha(fb, 100, 96, 760, 348, 0x06050D, 245);
            draw_filigree_divider(fb, 480, 96, 350, 0x7CF3FF);
            draw_filigree_divider(fb, 480, 444, 350, 0x7CF3FF);
            draw_gothic_header(fb, 480, 118, "CONTROLS", 0x9DEFFF, 3, 8);
            let rows = [
                ("Move & Double-Tap Skate", "Arrows / WASD / Stick (Double-Tap L/R)"),
                ("Jump & Momentum Long-Jump", "Z / Space / Cross"),
                ("Quick-Tap Ice Tackle (1 dmg)", "Tap X / Shift / Left-Click"),
                ("360 Bullet-Time Launch (2 dmg)", "Hold X / Left-Click -> Release"),
                ("Directional Frost Spikes", "Hold C / Q / Right-Click / L1"),
                ("Interact / Map / Pause", "Up  |  Tab: World Map  |  Enter: Pause"),
            ];
            for (i, (k, v)) in rows.iter().enumerate() {
                let ry = 178 + i as i32 * 36;
                draw_text_shadow(fb, 138, ry, k, 0x9DEFFF, 2);
                draw_text_shadow(fb, 470, ry, v, 0xFFF7E6, 2);
            }
            draw_text_centered(fb, 480, 408, "Press any key to return", 0x8F89AD, 2);
        }

        if self.world.mode == Mode::ConfirmOverwrite {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x040309, 185);
            fill_rect_alpha(fb, 250, 180, 460, 176, 0x090713, 244);
            draw_filigree_divider(fb, 480, 180, 210, 0xFF7B7B);
            draw_filigree_divider(fb, 480, 356, 210, 0xFF7B7B);
            draw_text_centered(fb, 480, 204, "Overwrite Sanctuary Save?", 0xFFD257, 2);
            for (i, lbl) in ["Yes, Begin Anew", "No, Keep Sanctuary Save"].iter().enumerate() {
                let sel = i as u8 == self.world.overwrite_cursor;
                let y = 254 + i as i32 * 38;
                draw_text_centered(
                    fb,
                    480,
                    y,
                    lbl,
                    if sel { 0xFFFFFF } else { 0x9490B2 },
                    2,
                );
            }
        }
        apply_vignette_lut(fb, &self.vignette_lut, 0x030208);
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05040B, 214);
        draw_filigree_divider(fb, 480, 88, 210, 0x7CF3FF);
        draw_filigree_divider(fb, 480, 448, 210, 0x7CF3FF);
        draw_gothic_header(fb, 480, 108, "PAUSED", 0xA8F4FF, 3, 8);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_centered(fb, 480, 148, room.name, 0x7CF3FF, 2);

        let music_lbl = if self.audio.music_enabled {
            "Music: On"
        } else {
            "Music: Off"
        };
        let items = [
            "Resume",
            "World Map",
            "Relics & Status",
            music_lbl,
            "Return to Cryo Sanctuary",
            "Title Screen",
        ];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 192 + i as i32 * 36;
            if sel {
                fill_rect_alpha(fb, 290, y - 5, 380, 28, 0x7CF3FF, 46);
            }
            draw_text_centered(
                fb,
                480,
                y,
                lbl,
                if sel { 0xFFFFFF } else { 0xB8C6DB },
                2,
            );
        }
        draw_text_centered(
            fb,
            480,
            418,
            "X: Resume     Tab / Select: Map     Z / Enter: Confirm",
            0x8F89AD,
            2,
        );
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05040B, 236);
        draw_filigree_divider(fb, 480, 44, 390, 0x7CF3FF);
        draw_filigree_divider(fb, 480, 496, 390, 0x7CF3FF);
        draw_gothic_header(fb, 480, 62, "THE CUBE — RELICS & STATUS", 0xA8F4FF, 3, 6);
        let secs = self.world.run_ticks / 60;
        draw_text_centered(
            fb,
            480,
            110,
            &format!(
                "Vessel {}/{}   ·   Armor {}   ·   Gold {}   ·   Shortcuts {}/2   ·   Time {}:{:02}",
                self.world.hp,
                self.world.stats.max_hp,
                self.world.soul_hp,
                self.world.gold,
                self.world.gates_open.count_ones(),
                secs / 60,
                secs % 60
            ),
            0xFFE27A,
            2,
        );
        draw_text_centered(
            fb,
            480,
            144,
            if self.world.spikes_unlocked {
                "Boon: Directional Frost Spikes  +  Double-Tap Ice-Skate"
            } else {
                "Boon: Double-Tap Ice-Skate  +  360 Aimed Launch (Seek The First Kiln)"
            },
            0x7CF3FF,
            2,
        );

        if self.world.items.is_empty() {
            draw_text_centered(
                fb,
                480,
                250,
                "No relics claimed yet — explore side chapels, merchant nooks, and sealed vaults.",
                0x8F88A8,
                2,
            );
        } else {
            for (i, &it) in self.world.items.iter().take(7).enumerate() {
                let y = 192 + i as i32 * 36;
                draw_item_icon(fb, 128, y - 2, it);
                draw_text_shadow(fb, 162, y, it.name(), it.color(), 2);
                draw_text_shadow(fb, 392, y, it.desc(), 0xD4DFF0, 2);
            }
        }
        draw_text_centered(
            fb,
            480,
            462,
            "X / Enter: Back       Tab / Select: World Map",
            0x8F89AD,
            2,
        );
    }
}
