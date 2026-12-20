//! Moody dark-gothic rendering layer for THE CUBE — Act 1: The Ashen Belfry:
//! - Glossy cyan Cube in jet-black sunglasses + single-face filled triangular Frost Spikes
//! - Cryo Font (Save Sanctuary), Tarnished Cathedral Bells, Iron-Rime Barriers, Brass Gate Levers,
//!   Wrought-Iron Portcullises, Ash Coffers, and Gothic Memorial Steles
//! - Cohesive gothic bestiary: Ash Husk, Censer Wisp, Shield Acolyte, Kiln Brute, THE KILN WARDEN
//! - Clean minimalist corner HUD (zero combo clutter!) + centered local radar + 25-room World Map
//! - Word-wrapped Dialogue Box contrasting solemn carved Stele inscriptions with The Cube's
//!   third-person deadpan reactions.

use crate::art::{draw_biome_backdrop, draw_room_tiles, draw_vignette};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::game::AmberGame;
use crate::gfx::{
    draw_line, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha, radial_glow,
};
use crate::items::{draw_coin_icon, draw_item_icon};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_ash_coffer, draw_ash_husk, draw_censer_wisp, draw_cryo_font, draw_cube_portrait,
    draw_door_emblem, draw_gate_lever, draw_kiln_brute, draw_kiln_warden, draw_merchant,
    draw_pedestal, draw_rime_barrier, draw_rune_tablet, draw_shield_acolyte, draw_tarnished_bell,
    draw_the_cube,
};
use crate::types::{Mode, Speaker, SpikeFace};
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;

/// Word-wrap `full_text` into lines of at most `max_chars`, then reveal only `shown_chars` total!
fn draw_wrapped_typewriter(
    fb: &mut [u32],
    x: i32,
    y: i32,
    full_text: &str,
    shown_chars: usize,
    max_chars: usize,
    col: u32,
) {
    let mut lines: Vec<String> = Vec::with_capacity(2);
    let mut cur = String::new();
    for word in full_text.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur.chars().count() + 1 + word.chars().count() <= max_chars {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(cur);
            cur = word.to_string();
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
        draw_text_shadow(fb, x, y + li as i32 * 11, &slice, col, 1);
        rem = rem.saturating_sub(n + 1);
    }
}

impl AmberGame {
    pub fn live_completion_pct(&self) -> u32 {
        let total = self.world.rooms.len().max(1) as f32;
        let vis = self.world.rooms.iter().filter(|r| r.visited).count() as f32 / total;
        let bos = if (self.world.bosses_defeated & 1) != 0 { 1.0 } else { 0.0 };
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
        cam_x: i32,
        cam_y: i32,
        sx_off: i32,
        sy_off: i32,
    ) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x6B1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x7D581B, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            RoomKind::Shop => (0x5E3E6E, 0xFFB042, if pulse { 0xFFE27A } else { 0xFF9F43 }),
            _ => (0x3D355C, 0x7CF3FF, if pulse { 0xE6FCFF } else { 0x62C8E8 }),
        };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        let truly_open = open && !gated_closed;

        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, ox, y - 4, 18, 72, INK);
                fill_rect(fb, ox, y - 2, 16, 68, frame_c);
                if truly_open {
                    radial_glow(fb, ox + 10, y + 32, 24, accent_c, 34);
                    fill_rect(fb, ox, y + 2, 12, 60, 0x07040C);
                    fill_rect(fb, ox + 12, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, ox + 18, y + 26, "<", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, ox + 2, y + 2, 14, 60, 0x0B0912);
                    for by in (y + 6..y + 58).step_by(10) {
                        fill_rect(fb, ox + 3, by, 14, 3, 0x4E5368);
                    }
                    fill_rect(fb, ox + 13, y + 2, 4, 60, 0x6E758F);
                    fill_circle(fb, ox + 15, y + 32, 3, 0xD94E4E);
                } else {
                    fill_rect(fb, ox + 4, y + 2, 8, 60, accent_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, ox + 20, y - 10, dest_kind, glow_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 18 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y - 4, 18, 72, INK);
                fill_rect(fb, x + 2, y - 2, 16, 68, frame_c);
                if truly_open {
                    radial_glow(fb, x + 8, y + 32, 24, accent_c, 34);
                    fill_rect(fb, x + 6, y + 2, 12, 60, 0x07040C);
                    fill_rect(fb, x + 4, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, x - 6, y + 26, ">", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x + 2, y + 2, 14, 60, 0x0B0912);
                    for by in (y + 6..y + 58).step_by(10) {
                        fill_rect(fb, x + 1, by, 14, 3, 0x4E5368);
                    }
                    fill_rect(fb, x + 1, y + 2, 4, 60, 0x6E758F);
                    fill_circle(fb, x + 3, y + 32, 3, 0xD94E4E);
                } else {
                    fill_rect(fb, x + 6, y + 2, 8, 60, accent_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, x - 2, y - 10, dest_kind, glow_c);
                }
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                fill_rect(fb, x - 4, oy, 72, 26, INK);
                fill_rect(fb, x - 2, oy, 68, 24, frame_c);
                if truly_open {
                    radial_glow(fb, x + 32, oy + 14, 24, accent_c, 30);
                    fill_rect(fb, x + 2, oy, 60, 20, 0x07040C);
                    fill_rect(fb, x - 2, oy + 20, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 26, "^", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x + 2, oy + 2, 60, 20, 0x0B0912);
                    for bx in (x + 6..x + 58).step_by(10) {
                        fill_rect(fb, bx, oy + 2, 3, 21, 0x6E758F);
                    }
                    fill_rect(fb, x + 2, oy + 19, 60, 4, 0x4E5368);
                    fill_circle(fb, x + 32, oy + 21, 3, 0xD94E4E);
                }
                if matches!(dest_kind, RoomKind::Treasure) {
                    draw_door_emblem(fb, x + 32, oy + 12, dest_kind, glow_c);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x - 2, y + 2, 68, 30, INK);
                fill_rect(fb, x + 2, y + 4, 60, 26, 0x07040C);
                for sx in (x + 10..x + 60).step_by(12) {
                    fill_rect(fb, sx, y + 5, 2, 24, 0x262038);
                }
                if truly_open {
                    fill_rect(fb, x + 2, y + 2, 60, 3, glow_c);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                } else if gated_closed {
                    fill_rect(fb, x - 2, y, 68, 6, INK);
                    fill_rect(fb, x, y + 1, 64, 4, 0x6E758F);
                    fill_circle(fb, x + 32, y + 3, 3, 0xD94E4E);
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
            ((self.world.tick as i32 * 7) % 5) - 2
        } else {
            0
        };
        let sy_off = if self.world.shake > 0 {
            ((self.world.tick as i32 * 13) % 5) - 2
        } else {
            0
        };
        let cam_xi = self.world.cam_x.round() as i32;
        let cam_yi = self.world.cam_y.round() as i32;
        let ox = sx_off - cam_xi;
        let oy = sy_off - cam_yi;
        let cur_idx = self.world.cur_room;
        let room = &self.world.rooms[cur_idx];
        let b_info = floor_biome(room.biome);

        // 1. Atmospheric parallax biome backdrop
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

        // 2. Wall torches & drifting ash/frost motes
        for &(tx, ty) in &room.torches {
            let flick = ((self.world.tick as f32 * 0.35 + tx as f32).sin() * 2.0) as i32;
            radial_glow(
                fb,
                tx + ox,
                ty - 4 + oy,
                42 + flick * 2,
                b_info.mote_color,
                56 + (flick.max(0) as u32 * 8),
            );
            fill_rect(fb, tx - 3 + ox, ty + 1 + oy, 6, 3, INK);
            fill_rect(fb, tx - 2 + ox, ty + 3 + oy, 4, 8, 0x3D2A24);
            fill_ellipse_alpha(
                fb,
                tx + ox,
                ty - 3 + oy,
                4,
                5 + flick.max(0),
                b_info.mote_color,
                250,
            );
            fill_circle(fb, tx + ox, ty - 2 + oy, 2, 0xFFF7B8);
            put_px(fb, tx + ox, ty - 2 + oy, 0xFFFFFF);
        }
        for m in 0..14u32 {
            let mx = ((m * 41 + room.biome * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 18 - (((self.world.tick + m * 23) % 234) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 5.0) as i32;
            fill_circle_alpha(fb, mx + drift, my, 1, b_info.mote_color, 115);
            put_px(fb, mx + drift, my, 0xFFF7E0);
        }

        // 3. Textured gothic stone masonry tiles
        let boss_lock = self.room_boss_locked();
        let down_gated = self.is_door_gated_closed(cur_idx, DoorSide::Down);
        draw_room_tiles(
            fb,
            room,
            b_info,
            cam_xi,
            cam_yi,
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
                cam_xi,
                cam_yi,
                sx_off,
                sy_off,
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
                cam_xi,
                cam_yi,
                sx_off,
                sy_off,
            );
            if r_closed
                && self.world.px > room.w as f32 * 16.0 - 76.0
                && (self.world.py - (room.door_r_row + 4) as f32 * 16.0).abs() < 48.0
                && self.world.dialogue.is_none()
            {
                draw_text_shadow(
                    fb,
                    room.w as i32 * 16 - 134 + ox,
                    room.door_r_row as i32 * 16 - 12 + oy,
                    "LOCKED FROM OTHER SIDE",
                    0xFF9E9E,
                    1,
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
                cam_xi,
                cam_yi,
                sx_off,
                sy_off,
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
                cam_xi,
                cam_yi,
                sx_off,
                sy_off,
            );
        }

        // 5. Cryo Font (Save Sanctuary), Brass Levers, Memorial Steles, Merchant Pilgrim
        if let Some((shx, shy)) = room.shrine {
            draw_cryo_font(fb, shx as i32 + ox, shy as i32 + oy, self.world.tick);
            if (self.world.px - shx).abs() < 40.0
                && (self.world.py - shy).abs() < 46.0
                && self.world.dialogue.is_none()
            {
                draw_text_shadow(
                    fb,
                    shx as i32 - 42 + ox,
                    shy as i32 - 48 + oy,
                    "UP: REST & SAVE",
                    0x9DEFFF,
                    1,
                );
            }
        }
        for lv in &room.levers {
            let pulled = (self.world.gates_open & (1u8 << lv.flag_id)) != 0;
            draw_gate_lever(fb, lv.x as i32 + ox, lv.y as i32 + oy, pulled);
            if !pulled
                && (self.world.px - lv.x).abs() < 34.0
                && (self.world.py - lv.y).abs() < 40.0
                && self.world.dialogue.is_none()
            {
                draw_text_shadow(
                    fb,
                    lv.x as i32 - 36 + ox,
                    lv.y as i32 - 36 + oy,
                    "STRIKE LEVER",
                    0xFFE27A,
                    1,
                );
            }
        }
        for tab in &room.tablets {
            let near = (self.world.px - tab.x).abs() < 30.0
                && (self.world.py - tab.y).abs() < 40.0
                && self.world.dialogue.is_none();
            draw_rune_tablet(fb, tab.x as i32 + ox, tab.y as i32 + oy, near, self.world.tick);
        }
        if let Some((mx, my)) = room.merchant {
            draw_merchant(fb, mx as i32 + ox, my as i32 + oy, self.world.tick);
            if (self.world.px - mx).abs() < 30.0
                && (self.world.py - my).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                draw_text_shadow(
                    fb,
                    mx as i32 - 24 + ox,
                    my as i32 - 66 + oy,
                    "UP: TALK",
                    0xFFE27A,
                    1,
                );
            }
        }

        // 6. Quiet diegetic arrival prompts (disappear once performed — zero arcade sign clutter!)
        if room.id == 0 && self.world.dialogue.is_none() {
            if (self.world.seen_flags & (1 << 12)) == 0 {
                draw_text_shadow(fb, 42 + ox, 196 + oy, "ARROWS / STICK: MOVE", 0x9DEFFF, 1);
            } else if (self.world.seen_flags & (1 << 13)) == 0 {
                draw_text_shadow(fb, 168 + ox, 164 + oy, "Z / SPACE: JUMP", 0x9DEFFF, 1);
            }
        } else if room.id == 1
            && (self.world.seen_flags & (1 << 14)) == 0
            && self.world.px > 210.0
            && self.world.dialogue.is_none()
        {
            draw_text_shadow(
                fb,
                232 + ox,
                196 + oy,
                "TAP X: TACKLE  ·  HOLD X: AIM",
                0xFFE27A,
                1,
            );
        }

        // 7. Tarnished Cathedral Bells & Iron-Rime Barriers
        for b in &room.bumpers {
            draw_tarnished_bell(
                fb,
                b.x as i32 + ox,
                b.y as i32 + oy,
                b.r as i32,
                b.hit_flash,
                self.world.tick,
            );
        }
        for bar in &room.barriers {
            if !bar.broken {
                draw_rime_barrier(
                    fb,
                    bar.x as i32 + ox,
                    bar.y as i32 + oy,
                    bar.w as i32,
                    bar.h as i32,
                    bar.shake,
                    self.world.tick,
                );
            }
        }

        // 8. Ash Coffers & Relic Pedestals
        for u in &room.urns {
            if !u.broken {
                draw_ash_coffer(fb, u.x as i32 + ox, u.y as i32 + oy);
            }
        }
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(
                    fb,
                    p.x as i32 + ox,
                    p.y as i32 + oy,
                    p.kind,
                    p.price,
                    self.world.gold,
                    self.world.tick,
                );
                if (self.world.px - p.x).abs() < 30.0
                    && (self.world.py - p.y).abs() < 46.0
                    && self.world.dialogue.is_none()
                {
                    let (label, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.color()),
                        PedestalKind::SoulOrb => ("SOUL SHIELD", 0x5CEBFF),
                        PedestalKind::HeartPotion => ("HEART VESSEL", 0xFF5A8A),
                    };
                    draw_text_shadow(
                        fb,
                        p.x as i32 - label.len() as i32 * 3 + ox,
                        p.y as i32 - 58 + oy,
                        label,
                        lcol,
                        1,
                    );
                    let pr = if p.price > 0 {
                        if self.world.gold >= p.price {
                            "UP: BUY"
                        } else {
                            "NEED GOLD"
                        }
                    } else {
                        "UP: CLAIM"
                    };
                    draw_text_shadow(
                        fb,
                        p.x as i32 - pr.len() as i32 * 3 + ox,
                        p.y as i32 - 68 + oy,
                        pr,
                        0xFFF2A6,
                        1,
                    );
                }
            }
        }

        // 9. Slide afterimages & Gold pickups
        for &(ax, ay, life, col) in &self.world.afterimages {
            fill_rect_alpha(
                fb,
                ax as i32 - 9 + ox,
                ay as i32 - 22 + oy,
                18,
                20,
                col,
                life as u32 * 17,
            );
        }
        for pk in &self.world.pickups {
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy;
            radial_glow(fb, x, y, 8, 0xFFD23F, 44);
            draw_coin_icon(fb, x, y, self.world.tick);
        }

        // 10. Cohesive Gothic Bestiary
        for e in &self.world.enemies {
            if !e.alive {
                continue;
            }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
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
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                let bar_y = match e.kind {
                    EnemyKind::KilnBrute => ey - 36,
                    EnemyKind::ShieldAcolyte => ey - 33,
                    EnemyKind::CenserWisp => ey - 19,
                    _ => ey - 18,
                };
                fill_rect(fb, ex - 8, bar_y, bw, 3, INK);
                fill_rect(fb, ex - 7, bar_y + 1, (fw - 2).max(1), 1, 0xFF5A5A);
            }
        }

        // 11. Glowing ember projectiles
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let r = (pr.size / 2).max(2);
            draw_line(
                fb,
                x - (pr.vx * 1.9) as i32,
                y - (pr.vy * 1.9) as i32,
                x,
                y,
                1,
                pr.color,
            );
            radial_glow(fb, x, y, r + 6, pr.color, 64);
            fill_circle(fb, x, y, r + 1, INK);
            fill_circle(fb, x, y, r, pr.color);
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        // 12. Bullet-time midnight dim overlay while holding Aim!
        if self.world.aiming && self.world.mode == Mode::Playing {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06081A, 128);
            for b in &room.bumpers {
                draw_tarnished_bell(
                    fb,
                    b.x as i32 + ox,
                    b.y as i32 + oy,
                    b.r as i32,
                    b.hit_flash,
                    self.world.tick,
                );
            }
            let (pts, bounce_pt) = self.simulate_aim_preview();
            for (i, &(px, py, post)) in pts.iter().enumerate() {
                let col = if post { 0xFFD23F } else { 0x9DEFFF };
                let r = if i % 2 == 0 { 2 } else { 1 };
                fill_circle_alpha(
                    fb,
                    px as i32 + ox,
                    py as i32 + oy,
                    r,
                    col,
                    if post { 245 } else { 220 },
                );
            }
            if let Some((bx, by)) = bounce_pt {
                let marker_c = if self.world.spikes_out {
                    0xB8F8FF
                } else {
                    0xFFD23F
                };
                draw_ring(fb, bx as i32 + ox, by as i32 + oy, 7, 1, marker_c, 240);
                if self.world.spikes_out {
                    draw_line(
                        fb,
                        bx as i32 - 3 + ox,
                        by as i32 - 3 + oy,
                        bx as i32 + 3 + ox,
                        by as i32 + 3 + oy,
                        1,
                        0xFFFFFF,
                    );
                    draw_line(
                        fb,
                        bx as i32 + 3 + ox,
                        by as i32 - 3 + oy,
                        bx as i32 - 3 + ox,
                        by as i32 + 3 + oy,
                        1,
                        0xFFFFFF,
                    );
                }
            }
        }

        // 13. THE CUBE! (with chunky triangular Frost Spikes ONLY on `spike_face`!)
        if self.world.mode != Mode::Dead {
            draw_the_cube(
                fb,
                self.world.px as i32 + ox,
                self.world.py as i32 + oy,
                self.world.facing_right,
                self.world.on_ground,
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
            let x = pt.x as i32 + ox;
            let y = pt.y as i32 + oy;
            if pt.size >= 3 {
                fill_circle_alpha(fb, x, y, pt.size / 2, pt.color, 220);
            } else {
                fill_rect(fb, x, y, pt.size, pt.size, pt.color);
            }
        }
        for &(swx, swy, life, col) in &self.world.shockwaves {
            let r = (24 - life as i32).max(4) + 2;
            draw_ring(
                fb,
                swx as i32 + ox,
                swy as i32 + oy,
                r,
                2,
                col,
                (life as u32 * 18).min(210),
            );
        }
        for d in &self.world.dmg_pops {
            draw_text_shadow(
                fb,
                d.x as i32 - d.text.len() as i32 * 3 + ox,
                d.y as i32 + oy,
                &d.text,
                d.color,
                1,
            );
        }

        draw_vignette(fb);
    }

    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 26;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_text_shadow(
            fb,
            (SCREEN_W as i32 - name.len() as i32 * 6) / 2,
            y0 - 11,
            name,
            0xFFF2C2,
            1,
        );
        fill_rect_alpha(fb, x0 - 4, y0 - 3, bw + 8, 12, 0x07040C, 215);
        stroke_rect(fb, x0 - 2, y0 - 1, bw + 4, 8, 0xFFE26A);
        if fill_w > 0 {
            fill_rect(
                fb,
                x0,
                y0,
                fill_w,
                6,
                if hp <= max_hp / 2 { 0xFF3E4D } else { 0xC93845 },
            );
            fill_rect(fb, x0, y0, fill_w, 2, 0xFFF2C2);
        }
        fill_circle(fb, x0 - 5, y0 + 3, 3, 0xFFE26A);
        fill_circle(fb, x0 + bw + 5, y0 + 3, 3, 0xFFE26A);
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
                    0x05030A,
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

        // --- Minimalist Gothic Corner HUD (zero combo clutter!) ---
        let live_pct = self.live_completion_pct();
        let fb = &mut self.fb;
        let mut hx = 14;
        for i in 0..self.world.stats.max_hp.min(10) {
            let filled = i < self.world.hp;
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, if filled { 0x3BA8E8 } else { 0x1D1E2E });
            if filled {
                fill_circle(fb, hx - 1, 11, 2, 0x9DEFFF);
                put_px(fb, hx - 1, 10, 0xFFFFFF);
            }
            hx += 11;
        }
        for _ in 0..self.world.soul_hp.min(4) {
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, 0xFFD23F);
            put_px(fb, hx - 1, 10, 0xFFFFFF);
            hx += 11;
        }

        draw_coin_icon(fb, 14, 26, self.world.tick);
        draw_text_shadow(fb, 22, 23, &format!("{}", self.world.gold), 0xFFD23F, 1);

        // Subtle Air-Launch crystal pip + Frost Spikes indicator
        let air_ready = self.world.on_ground
            || self.world.clinging_wall != 0
            || self.world.air_launches_left > 0;
        fill_circle(fb, 54, 26, 3, INK);
        fill_circle(fb, 54, 26, 2, if air_ready { 0x7CF3FF } else { 0x26293B });
        if self.world.spikes_unlocked {
            let scol = if self.world.spikes_out {
                0xFFFFFF
            } else {
                0x6E859E
            };
            draw_text_shadow(
                fb,
                64,
                23,
                if self.world.spikes_out {
                    "SPIKES"
                } else {
                    "C:SPIKE"
                },
                scol,
                1,
            );
        }

        // Local Centered Corner Radar (Castlevania-style 7×5 window around current room!)
        let cur_r = &self.world.rooms[self.world.cur_room];
        let mm_x0 = SCREEN_W as i32 - 64;
        let mm_y0 = 8;
        fill_rect_alpha(fb, mm_x0, mm_y0, 56, 34, 0x07040E, 175);
        stroke_rect(fb, mm_x0, mm_y0, 56, 34, 0x4A4169);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let dx = r.gx - cur_r.gx;
            let dy = r.gy - cur_r.gy;
            if dx.abs() > 3 || dy.abs() > 2 {
                continue;
            }
            let rx = mm_x0 + 25 + dx * 7;
            let ry = mm_y0 + 15 + dy * 6;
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
            fill_rect(fb, rx, ry, 6, 4, col);
        }

        // Bottom Boss HP bar (`THE KILN WARDEN`)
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
            draw_text_shadow(
                fb,
                240 - r.name.len() as i32 * 3,
                16,
                r.name,
                floor_biome(r.biome).mote_color,
                1,
            );
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.banner {
            fill_rect_alpha(fb, 100, 52, 280, 30, 0x090512, 212);
            fill_rect(fb, 116, 52, 248, 1, col);
            fill_rect(fb, 116, 81, 248, 1, col);
            draw_text_shadow(fb, 240 - t1.len() as i32 * 3, 57, t1, col, 1);
            draw_text_shadow(fb, 240 - t2.len() as i32 * 3, 69, t2, 0xECFCFF, 1);
        }
        if let Some((biome_id, frames_left)) = self.world.biome_card {
            let elapsed = 165u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 {
                (elapsed as u32 * 220) / 24
            } else if frames_left < 36 {
                (frames_left as u32 * 220) / 36
            } else {
                220
            };
            let b = floor_biome(biome_id);
            let cy = 88;
            fill_rect_alpha(
                fb,
                24,
                cy - 26,
                SCREEN_W as i32 - 48,
                54,
                0x06040C,
                (alpha * 5) / 10,
            );
            let line_w = ((alpha * 256) / 220) as i32;
            fill_rect_alpha(fb, 240 - line_w / 2, cy - 18, line_w, 1, b.mote_color, alpha);
            fill_rect_alpha(fb, 240 - line_w / 2, cy + 20, line_w, 1, b.mote_color, alpha);
            if alpha > 75 {
                draw_text_shadow(
                    fb,
                    240 - b.name.len() as i32 * 6,
                    cy - 10,
                    b.name,
                    0xF4F8FF,
                    2,
                );
                draw_text_shadow(
                    fb,
                    240 - b.sub.len() as i32 * 3,
                    cy + 8,
                    b.sub,
                    b.mote_color,
                    1,
                );
            }
        }

        // Word-wrapped Dialogue Box (docked cleanly at top when characters stand on lower floor!)
        if let Some(ref dlg) = self.world.dialogue {
            let player_screen_y = self.world.py - self.world.cam_y;
            let by = if player_screen_y > 165.0 {
                46
            } else {
                SCREEN_H as i32 - 58
            };
            let is_stele = dlg.speaker == Speaker::Tablet && dlg.page_idx == 0;
            let border_c = if is_stele { 0x9C8EC4 } else { 0x7CF3FF };
            fill_rect_alpha(fb, 28, by, 424, 48, 0x07050E, 236);
            fill_rect(fb, 46, by, 388, 1, border_c);
            fill_rect(fb, 46, by + 47, 388, 1, border_c);

            if is_stele {
                draw_text_shadow(fb, 44, by + 7, "CARVED STELE", 0xC8B8E8, 1);
                draw_wrapped_typewriter(
                    fb,
                    44,
                    by + 20,
                    dlg.current_text(),
                    dlg.char_idx,
                    64,
                    0xDCE6F7,
                );
            } else {
                let rising = dlg.current_text().contains('?');
                draw_cube_portrait(fb, 38, by + 10, rising);
                let lbl = match dlg.speaker {
                    Speaker::Merchant => "PILGRIM MERCHANT",
                    _ => "THE CUBE",
                };
                draw_text_shadow(fb, 74, by + 7, lbl, 0x7CF3FF, 1);
                draw_wrapped_typewriter(
                    fb,
                    74,
                    by + 20,
                    dlg.current_text(),
                    dlg.char_idx,
                    57,
                    0xFFF7E0,
                );
            }
            if dlg.is_page_done() && (self.world.tick / 14) % 2 == 0 {
                draw_text_shadow(fb, 404, by + 35, "Z/OK >", 0xFFD23F, 1);
            }
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08030B, 180);
                fill_rect(fb, 118, 94, 244, 1, 0x7CF3FF);
                fill_rect(fb, 118, 168, 244, 1, 0x7CF3FF);
                draw_text_shadow(fb, 148, 106, "MELTED?", 0x9DEFFF, 2);
                draw_text_shadow(
                    fb,
                    126,
                    132,
                    "UM... THE CUBE IS A PUDDLE, UH, YEAH?",
                    0xFFE26A,
                    1,
                );
                draw_text_shadow(fb, 128, 152, "ENTER/Z: WAKE AT SANCTUARY", 0x7CF3FF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08040E, 198);
                fill_rect(fb, 86, 70, 308, 2, 0x7CF3FF);
                fill_rect(fb, 86, 188, 308, 2, 0x7CF3FF);
                draw_text_shadow(fb, 108, 84, "ACT I COMPLETE", 0x9DEFFF, 2);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(
                    fb,
                    120,
                    114,
                    &format!(
                        "THE ASHEN BELFRY  ·  {}%  ·  TIME {}:{:02}",
                        live_pct,
                        secs / 60,
                        secs % 60
                    ),
                    0xFFF2A6,
                    1,
                );
                draw_text_shadow(
                    fb,
                    98,
                    134,
                    "UM... THE CUBE COOLED DOWN KILN ONE, UH, YEAH?",
                    0x7CF3FF,
                    1,
                );
                draw_text_shadow(
                    fb,
                    104,
                    164,
                    "ENTER/Z: EXPLORE BELFRY  |  UP: NEW GAME",
                    0xECFCFF,
                    1,
                );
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
                0x05030A,
                self.world.fade_alpha as u32,
            );
        }
    }

    fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 232);
        stroke_rect(fb, 20, 14, 440, 242, 0x7CF3FF);
        draw_text_shadow(fb, 34, 22, "THE ASHEN BELFRY", 0x9DEFFF, 2);
        let secs = self.world.run_ticks / 60;
        let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
        draw_text_shadow(
            fb,
            262,
            26,
            &format!(
                "{}/{} ROOMS  ·  {}%  ·  {}:{:02}",
                visited_cnt,
                self.world.rooms.len(),
                self.live_completion_pct(),
                secs / 60,
                secs % 60
            ),
            0xFFE26A,
            1,
        );

        // Clean 7×6 grid fitting gx in -3..=3 and gy in -2..=3 with zero overlap!
        let (ox, oy, sx, sy, cw, ch) = (224, 96, 46, 24, 34, 16);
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
                    ry + 6,
                    sx - cw,
                    4,
                    if g_closed { 0xD94E4E } else { 0x7A7296 },
                );
            }
            if r.door_d {
                let g_closed = self.is_door_gated_closed(i, DoorSide::Down);
                fill_rect(
                    fb,
                    rx + 15,
                    ry + ch,
                    4,
                    sy - ch,
                    if g_closed { 0xD94E4E } else { 0x7A7296 },
                );
            }
            let col = if r.kind == RoomKind::Boss {
                0x7A2136
            } else if r.shrine.is_some() {
                0x1F5E5B
            } else if r.merchant.is_some() {
                0x5E3E6E
            } else if r.kind == RoomKind::Treasure {
                0x6E5A20
            } else {
                match r.biome {
                    1 => 0x2B4263,
                    2 => 0x353154,
                    3 => 0x2C3847,
                    4 => 0x572629,
                    _ => 0x3D4675,
                }
            };
            fill_rect(fb, rx, ry, cw, ch, col);
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 {
                0xFFFFFF
            } else {
                0x7CF3FF
            };
            stroke_rect(fb, rx, ry, cw, ch, border);
            if r.shrine.is_some() {
                draw_text(fb, rx + 14, ry + 4, "S", 0xB8FFCA, 1);
            } else if r.merchant.is_some() {
                draw_text(fb, rx + 14, ry + 4, "M", 0xFFE27A, 1);
            } else if r.kind == RoomKind::Boss {
                draw_text(fb, rx + 14, ry + 4, "B", 0xFF9E9E, 1);
            } else if r.id == 24 {
                draw_text(fb, rx + 14, ry + 4, "^", 0xFFFFFF, 1);
            } else if r.kind == RoomKind::Treasure {
                draw_text(fb, rx + 14, ry + 4, "R", 0xFFD23F, 1);
            }
        }

        draw_text_shadow(
            fb,
            34,
            204,
            "S: SANCTUARY   M: MERCHANT   B: KILN BOSS   R: RELIC   ^: SPIRE",
            0xB8C6DB,
            1,
        );
        let cur = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(
            fb,
            34,
            220,
            &format!(
                "HERE: {}  ({})",
                cur.name,
                floor_biome(cur.biome).name
            ),
            0x7CF3FF,
            1,
        );
        draw_text_shadow(
            fb,
            34,
            236,
            "X / START: PAUSE MENU     TAB / SELECT: RESUME",
            0x9C94B8,
            1,
        );
    }

    fn render_title_screen(&self, fb: &mut [u32]) {
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 165 {
                (8 + t / 9, 10 + t / 13, 26 + t / 8)
            } else {
                let h = t - 165;
                (30 + h / 3, 17 + h / 6, 38 - (h / 5).min(20))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W]
                .fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
        for s in 0..54u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 142) as i32 + 4;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            put_px(
                fb,
                sx,
                sy,
                if blink {
                    0xE6FCFF
                } else if s % 3 == 0 {
                    0x7CF3FF
                } else {
                    0x5E5485
                },
            );
        }
        let (mx, my) = (332, 84);
        radial_glow(fb, mx, my, 84, 0x5CEBFF, 36);
        radial_glow(fb, mx, my, 52, 0xB8F8FF, 52);
        fill_circle(fb, mx, my, 29, 0xE6FCFF);
        fill_circle(fb, mx - 8, my - 6, 6, 0xBFE8F5);
        fill_circle(fb, mx + 10, my + 7, 5, 0xB2DFEE);

        for x in 0..SCREEN_W as i32 {
            let ridge = 188
                + ((x as f32 * 0.018).sin() * 14.0) as i32
                + ((x as f32 * 0.045).cos() * 6.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x161229);
        }
        // Sunken gothic belfry spires smoking with warm kiln embers
        for &(tx, th, w) in &[(266, 80, 20), (378, 138, 24), (426, 100, 28)] {
            fill_rect(fb, tx, 228 - th, w, th, 0x120D20);
            fill_rect(fb, tx + 2, 228 - th, 3, th, 0x261E40);
            draw_line(
                fb,
                tx + w / 2,
                228 - th - 26,
                tx - 2,
                228 - th,
                2,
                0x120D20,
            );
            draw_line(
                fb,
                tx + w / 2,
                228 - th - 26,
                tx + w + 2,
                228 - th,
                2,
                0x120D20,
            );
            fill_ellipse_alpha(fb, tx + w / 2, 228 - th - 6, w / 2, 14, 0x120D20, 256);
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 {
                0xFFD23F
            } else {
                0xD9531A
            };
            fill_rect(fb, tx + w / 2 - 2, 228 - th + 16, 4, 12, wcol);
            radial_glow(fb, tx + w / 2, 228 - th + 22, 16, 0xFF9F43, 38);
            if th > 88 {
                fill_rect(fb, tx + w / 2 - 2, 228 - th + 42, 4, 10, wcol);
            }
        }
        for row in 0..32i32 {
            let t = row as f32 / 32.0;
            fill_rect_alpha(
                fb,
                0,
                192 + row,
                SCREEN_W as i32,
                1,
                0x3A2E5E,
                (t * t * 58.0) as u32,
            );
        }
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x110B1A);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 3, 0x5C4D7D);
        for &fx in &[294, 412] {
            let fl = ((self.world.tick as f32 * 0.3 + fx as f32).sin() * 2.0) as i32;
            radial_glow(fb, fx, 206, 42 + fl * 2, 0xFF8838, 66);
            fill_rect(fb, fx - 6, 214, 12, 10, 0x2D233D);
            fill_ellipse_alpha(fb, fx, 209, 5, 6 + fl.max(0), 0xFF7B29, 250);
            fill_circle(fb, fx, 210, 3, 0xFFF7B8);
        }

        // Heroic deadpan THE CUBE gazing toward the Ashen Belfry!
        draw_the_cube(
            fb,
            353,
            224,
            false,
            true,
            false,
            false,
            false,
            SpikeFace::Left,
            false,
            0.0,
            if (self.world.tick / 35) % 4 == 0 { 8 } else { 0 },
            self.world.tick,
        );

        radial_glow(fb, 104, 62, 74, 0x5CEBFF, 28);
        draw_text_shadow(fb, 38, 34, "THE", 0x9DEFFF, 4);
        draw_text_shadow(fb, 38, 66, "CUBE", 0xFFFFFF, 4);
        fill_rect(fb, 38, 100, 174, 2, 0x7CF3FF);
        fill_circle(fb, 214, 101, 2, 0xFFFFFF);
        draw_text_shadow(fb, 38, 108, "ACT I: THE ASHEN BELFRY", 0xE8C89B, 1);

        let labels: &[&str] = if self.meta.has_save {
            &["CONTINUE", "NEW GAME", "CONTROLS", "EXIT"]
        } else {
            &["NEW GAME", "CONTROLS", "EXIT"]
        };
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.title_cursor;
            let y = 144 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 36, y - 3, 136, 13, 0x7CF3FF, 52);
                fill_circle(fb, 46, y + 3, 2, 0xFFFFFF);
                radial_glow(fb, 46, y + 3, 10, 0x7CF3FF, 65);
            }
            draw_text_shadow(
                fb,
                56,
                y,
                lbl,
                if sel { 0xFFFFFF } else { 0x9C94B8 },
                1,
            );
        }
        if self.meta.has_save {
            let st = format!(
                "SANCTUARY SAVE  ·  {}% EXPLORED",
                self.meta.completion_pct(self.world.rooms.len())
            );
            draw_text_shadow(fb, 38, 244, &st, 0x7CF3FF, 1);
        } else {
            draw_text_shadow(fb, 38, 244, "UP/DOWN: SELECT   ENTER/Z: BEGIN", 0x9C94B8, 1);
        }

        if self.world.show_controls {
            fill_rect_alpha(fb, 40, 68, 400, 148, 0x07040E, 244);
            fill_rect(fb, 60, 68, 360, 1, 0x7CF3FF);
            fill_rect(fb, 60, 215, 360, 1, 0x7CF3FF);
            draw_text_shadow(fb, 198, 80, "CONTROLS", 0x7CF3FF, 2);
            draw_text_shadow(
                fb,
                68,
                110,
                "MOVE / AIM       : ARROWS / WASD / STICK / MOUSE",
                0xECFCFF,
                1,
            );
            draw_text_shadow(
                fb,
                68,
                126,
                "JUMP / WALL-KICK : Z / SPACE / CROSS",
                0xECFCFF,
                1,
            );
            draw_text_shadow(
                fb,
                68,
                142,
                "ICE TACKLE       : TAP X / SHIFT / CLICK (1 DMG)",
                0x9DEFFF,
                1,
            );
            draw_text_shadow(
                fb,
                68,
                158,
                "AIMED LAUNCH     : HOLD X -> RELEASE! (2 DMG)",
                0x7CF3FF,
                1,
            );
            draw_text_shadow(
                fb,
                68,
                174,
                "FROST SPIKES     : HOLD C / R-CLICK / L1 (1 SIDE)",
                0xFFD23F,
                1,
            );
            draw_text_shadow(
                fb,
                68,
                190,
                "INTERACT / READ  : UP  |  TAB: MAP  |  ENTER: PAUSE",
                0x57E37A,
                1,
            );
        }

        if self.world.mode == Mode::ConfirmOverwrite {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 175);
            fill_rect_alpha(fb, 128, 92, 224, 84, 0x0B0814, 240);
            fill_rect(fb, 142, 92, 196, 1, 0xFF7B7B);
            fill_rect(fb, 142, 175, 196, 1, 0xFF7B7B);
            draw_text_shadow(fb, 162, 106, "OVERWRITE SAVE?", 0xFFD23F, 1);
            for (i, lbl) in ["YES, NEW JOURNEY", "NO, KEEP SAVE"].iter().enumerate() {
                let sel = i as u8 == self.world.overwrite_cursor;
                let y = 128 + i as i32 * 18;
                if sel {
                    fill_circle(fb, 168, y + 3, 2, 0x7CF3FF);
                }
                draw_text_shadow(
                    fb,
                    178,
                    y,
                    lbl,
                    if sel { 0xFFFFFF } else { 0x9C94B8 },
                    1,
                );
            }
        }
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 208);
        fill_rect(fb, 148, 46, 184, 1, 0x7CF3FF);
        fill_rect(fb, 148, 220, 184, 1, 0x7CF3FF);
        draw_text_shadow(fb, 196, 56, "PAUSED", 0x9DEFFF, 2);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(
            fb,
            240 - room.name.len() as i32 * 3,
            76,
            room.name,
            0x7CF3FF,
            1,
        );
        let music_lbl = if self.audio.music_enabled {
            "MUSIC: ON"
        } else {
            "MUSIC: OFF"
        };
        let items = [
            "RESUME",
            "WORLD MAP",
            "RELICS & STATUS",
            music_lbl,
            "RETURN TO SANCTUARY",
            "TITLE SCREEN",
        ];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 98 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 146, y - 3, 188, 13, 0x7CF3FF, 52);
                fill_circle(fb, 154, y + 3, 2, 0xFFFFFF);
            }
            draw_text_shadow(
                fb,
                164,
                y,
                lbl,
                if sel { 0xFFFFFF } else { 0xB8C6DB },
                1,
            );
        }
        draw_text_shadow(fb, 146, 206, "X: BACK  SEL/TAB: MAP  Z: OK", 0x9C94B8, 1);
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 232);
        fill_rect(fb, 36, 20, 408, 1, 0x7CF3FF);
        fill_rect(fb, 36, 250, 408, 1, 0x7CF3FF);
        draw_text_shadow(fb, 42, 28, "THE CUBE — STATUS", 0x9DEFFF, 2);
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(
            fb,
            42,
            56,
            &format!(
                "HP {}/{}   SHIELDS {}   GOLD {}   SHORTCUTS {}/2   TIME {}:{:02}",
                self.world.hp,
                self.world.stats.max_hp,
                self.world.soul_hp,
                self.world.gold,
                self.world.gates_open.count_ones(),
                secs / 60,
                secs % 60
            ),
            0xFFE26A,
            1,
        );
        draw_text_shadow(
            fb,
            42,
            76,
            if self.world.spikes_unlocked {
                "BOON: DIRECTIONAL FROST SPIKES (HOLD C / R-CLICK / L1)"
            } else {
                "BOON: ICE TACKLE & 360 AIMED LAUNCH (SEEK THE FIRST KILN)"
            },
            0x7CF3FF,
            1,
        );
        if self.world.items.is_empty() {
            draw_text_shadow(
                fb,
                42,
                108,
                "NO RELICS CLAIMED YET — EXPLORE SIDE CHAPELS & VAULTS",
                0x8F88A8,
                1,
            );
        } else {
            for (i, &it) in self.world.items.iter().take(6).enumerate() {
                let y = 104 + i as i32 * 18;
                draw_item_icon(fb, 42, y - 1, it);
                draw_text_shadow(fb, 58, y, it.name(), it.color(), 1);
                draw_text_shadow(fb, 198, y, it.desc(), 0xC8D4E8, 1);
            }
        }
        draw_text_shadow(fb, 148, 234, "X/ENTER: BACK   SEL/TAB: MAP", 0x9C94B8, 1);
    }
}
