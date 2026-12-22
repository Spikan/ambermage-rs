//! Crisp `480×270` 16-bit/32-bit Moody Twilight Gothic renderer for THE CUBE — Act I: The Ashen Belfry:
//! - True pixel-art twilight masonry, stained glass, warm lantern pools & Ashton cameo!
//! - Mixed-case dialogue box with Cube & Ashton portraits (word-wrapped, top-docked on floor)
//! - World Map & Corner Radar with **clear pulsing amber unexplored-exit stubs & room previews!**

use crate::art::{draw_biome_backdrop, draw_foreground_silhouettes, draw_room_tiles};
mod map;
mod menus;

use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    stroke_rect, text_width, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{
    apply_vignette_lut, draw_line, draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha,
    radial_glow,
};
use crate::items::draw_coin_icon;
use crate::png_sheet::SpriteKey;
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_ash_coffer, draw_ash_husk, draw_ashton, draw_ashton_portrait, draw_censer_wisp,
    draw_cryo_font, draw_cube_portrait, draw_door_emblem, draw_gate_lever, draw_kiln_brute,
    draw_kiln_warden, draw_merchant, draw_pedestal, draw_rime_barrier, draw_rune_tablet,
    draw_shield_acolyte, draw_tarnished_bell, draw_the_cube,
};
use crate::types::{InputDevice, Mode, Speaker};
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;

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
            if text_width(&probe, 1) <= max_px_w {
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
        draw_text_shadow(fb, x, y + li as i32 * 11, &slice, col, 1);
        rem = rem.saturating_sub(n + 1);
    }
}

impl CubeGame {
    pub fn live_completion_pct(&self) -> u32 {
        crate::save::compute_completion_pct(
            self.world.rooms.iter().filter(|r| r.visited).count(),
            self.world.rooms.len(),
            self.world.progress.bosses_defeated,
            self.world.progress.spikes_unlocked,
            self.world.progress.gates_open,
            self.world.progress.items.len(),
        )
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
        door: &crate::world::DoorLink,
        dest_kind: RoomKind,
        open: bool,
        gated_closed: bool,
        ox: i32,
        oy: i32,
    ) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x6B1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x7D581B, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            RoomKind::Shop => (0x5E3E6E, 0xFFB042, if pulse { 0xFFE27A } else { 0xFF9F43 }),
            _ => (0x3D355C, 0x7CF3FF, if pulse { 0xE6FCFF } else { 0x62C8E8 }),
        };
        let truly_open = open && !gated_closed;

        match door.side {
            DoorSide::Left => {
                let y = door.pos as i32 * TILE + oy;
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
                let y = door.pos as i32 * TILE + oy;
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
                let x = door.pos as i32 * TILE + ox;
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
                let x = door.pos as i32 * TILE + ox;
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

    pub(crate) fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.fx.shake > 0 {
            ((self.world.tick as i32 * 7) % 5) - 2
        } else {
            0
        };
        let sy_off = if self.world.fx.shake > 0 {
            ((self.world.tick as i32 * 13) % 5) - 2
        } else {
            0
        };
        let ox = sx_off - self.world.cam_x.round() as i32;
        let oy = sy_off - self.world.cam_y.round() as i32;
        let cur_idx = self.world.cur_room;
        let room = &self.world.rooms[cur_idx];
        let b_info = floor_biome(room.biome);

        draw_biome_backdrop(
            fb,
            room.id,
            b_info,
            room.kind,
            self.world.tick,
            self.world.cam_x,
            self.world.cam_y,
            sx_off,
            sy_off,
        );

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
            fill_ellipse_alpha(fb, tx + ox, ty - 3 + oy, 4, 5 + flick.max(0), b_info.mote_color, 250);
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

        for door in &room.doors {
            let dest = &self.world.rooms[door.target_room];
            let dest_kind = dest.kind;
            let closed = self.is_door_link_closed(door);
            self.draw_world_door(fb, room, door, dest_kind, !boss_lock, closed, ox, oy);
            // Diegetic Cryo Font wayfinding: cool frost mist & pulsing Font diamond on doorways leading to a sanctuary!
            if !closed && dest.shrine.is_some() {
                let (dx_base, dy_base) = match door.side {
                    DoorSide::Left => (ox + 18, door.pos as i32 * TILE + 32 + oy),
                    DoorSide::Right => (room.w as i32 * TILE - 18 + ox, door.pos as i32 * TILE + 32 + oy),
                    DoorSide::Up => (door.pos as i32 * TILE + 32 + ox, oy + 26),
                    DoorSide::Down => (door.pos as i32 * TILE + 32 + ox, (room.h as i32 - 2) * TILE - 10 + oy),
                };
                radial_glow(fb, dx_base, dy_base, 26, 0x62E8FF, 38);
                for k in 0..4i32 {
                    let drift = (self.world.tick as i32 + k * 11) % 28;
                    let sway = (((self.world.tick as f32 * 0.08) + k as f32 * 1.7).sin() * 8.0) as i32;
                    let (mx, my) = match door.side {
                        DoorSide::Left => (dx_base + drift, dy_base + sway),
                        DoorSide::Right => (dx_base - drift, dy_base + sway),
                        DoorSide::Up => (dx_base + sway, dy_base + drift),
                        DoorSide::Down => (dx_base + sway, dy_base - drift),
                    };
                    fill_circle_alpha(fb, mx, my, 2, 0x9DEFFF, 130);
                }
                let bob = ((self.world.tick as f32 * 0.1).sin() * 2.0) as i32;
                let ix = if door.side == DoorSide::Left { dx_base + 12 } else if door.side == DoorSide::Right { dx_base - 12 } else { dx_base };
                let iy = dy_base - 24 + bob;
                fill_circle(fb, ix, iy, 4, 0x162C42);
                fill_circle(fb, ix, iy, 3, 0x7CF3FF);
                put_px(fb, ix - 1, iy - 1, 0xFFFFFF);
            }
            if door.side == DoorSide::Right
                && closed
                && self.world.player.px > room.w as f32 * 16.0 - 76.0
                && (self.world.player.py - (door.pos + 4) as f32 * 16.0).abs() < 48.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(
                    fb,
                    room.w as i32 * 16 - 78 + ox,
                    door.pos as i32 * 16 - 12 + oy,
                    "Locked from other side",
                    0xFF9E9E,
                    1,
                );
            }
        }

        let dev = self.world.input.input_device;
        if let Some((shx, shy)) = room.shrine {
            draw_cryo_font(fb, shx as i32 + ox, shy as i32 + oy, self.world.tick);
            if (self.world.player.px - shx).abs() < 40.0
                && (self.world.player.py - shy).abs() < 46.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Rest", dev.up());
                draw_text_centered(fb, shx as i32 + ox, shy as i32 - 48 + oy, &msg, 0x9DEFFF, 1);
            }
        }
        for lv in &room.levers {
            let pulled = (self.world.progress.gates_open & (1u8 << lv.flag_id)) != 0;
            draw_gate_lever(fb, lv.x as i32 + ox, lv.y as i32 + oy, pulled);
            if !pulled
                && (self.world.player.px - lv.x).abs() < 34.0
                && (self.world.player.py - lv.y).abs() < 40.0
                && self.world.dialogue.is_none()
            {
                draw_text_centered(fb, lv.x as i32 + ox, lv.y as i32 - 36 + oy, "Hit Lever", 0xFFE27A, 1);
            }
        }
        for tab in &room.tablets {
            let near = (self.world.player.px - tab.x).abs() < 30.0
                && (self.world.player.py - tab.y).abs() < 40.0
                && self.world.dialogue.is_none();
            draw_rune_tablet(fb, tab.x as i32 + ox, tab.y as i32 + oy, near, self.world.tick);
            if near {
                let msg = format!("[{}] Read", dev.up());
                draw_text_centered(fb, tab.x as i32 + ox, tab.y as i32 - 44 + oy, &msg, 0x9DEFFF, 1);
            }
        }
        if let Some((ax, ay)) = room.ashton {
            if !self.sprites.blit_bottom_center(SpriteKey::Ashton, fb, ax as i32 + ox, ay as i32 + oy, self.world.player.px <= ax, false) {
                draw_ashton(fb, ax as i32 + ox, ay as i32 + oy, self.world.player.px > ax, self.world.tick);
            }
            if (self.world.player.px - ax).abs() < 34.0
                && (self.world.player.py - ay).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Ashton", dev.up());
                draw_text_centered(fb, ax as i32 + ox, ay as i32 - 36 + oy, &msg, 0xFF9EA8, 1);
            }
        }
        if let Some((mx, my)) = room.merchant {
            if !self.sprites.blit_bottom_center(SpriteKey::Merchant, fb, mx as i32 + ox, my as i32 + oy, false, false) {
                draw_merchant(fb, mx as i32 + ox, my as i32 + oy, self.world.tick);
            }
            if (self.world.player.px - mx).abs() < 30.0
                && (self.world.player.py - my).abs() < 42.0
                && self.world.dialogue.is_none()
            {
                let msg = format!("[{}] Shop", dev.up());
                draw_text_centered(fb, mx as i32 + ox, my as i32 - 42 + oy, &msg, 0xFFE27A, 1);
            }
        }

        if room.id == 0 && self.world.dialogue.is_none() {
            if (self.world.progress.seen_flags & (1 << 12)) == 0 {
                let msg = format!("Double-tap {} to skate", dev.skate_dirs());
                draw_text_centered(fb, 118 + ox, 198 + oy, &msg, 0x9DEFFF, 1);
            } else if (self.world.progress.seen_flags & (1 << 13)) == 0 {
                let msg = format!("[{}] Jump", dev.jump_wide());
                draw_text_centered(fb, 196 + ox, 166 + oy, &msg, 0x9DEFFF, 1);
            }
        } else if room.id == 1
            && (self.world.progress.seen_flags & (1 << 14)) == 0
            && self.world.player.px > 210.0
            && self.world.dialogue.is_none()
        {
            let msg = format!("Tap [{}] Tackle   Hold [{}] Aim", dev.dash(), dev.dash());
            draw_text_centered(fb, 304 + ox, 198 + oy, &msg, 0xFFE27A, 1);
        }

        for b in &room.bumpers {
            draw_tarnished_bell(fb, b.x as i32 + ox, b.y as i32 + oy, b.r as i32, b.hit_flash, self.world.tick);
        }
        for bar in &room.barriers {
            if !bar.broken {
                draw_rime_barrier(fb, bar.x as i32 + ox, bar.y as i32 + oy, bar.w as i32, bar.h as i32, bar.shake, self.world.tick);
            }
        }

        for u in &room.urns {
            if !u.broken {
                draw_ash_coffer(fb, u.x as i32 + ox, u.y as i32 + oy);
            }
        }
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + ox, p.y as i32 + oy, p.kind, p.price, self.world.progress.gold, self.world.tick);
                if (self.world.player.px - p.x).abs() < 28.0
                    && (self.world.player.py - p.y).abs() < 46.0
                    && self.world.dialogue.is_none()
                {
                    let (label, desc, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.desc(), it.color()),
                        PedestalKind::SoulOrb => ("Frost Armor", "+1 Frost Armor shard", 0x5CEBFF),
                    };
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 58 + oy, label, lcol, 1);
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 48 + oy, desc, 0xC8D4E8, 1);
                    let pr = if p.price > 0 {
                        if self.world.progress.gold >= p.price {
                            format!("[{}] Buy", dev.up())
                        } else {
                            "Need Gold".to_string()
                        }
                    } else {
                        format!("[{}] Claim", dev.up())
                    };
                    draw_text_centered(fb, p.x as i32 + ox, p.y as i32 - 70 + oy, &pr, 0xFFF2A6, 1);
                }
            }
        }

        for &(ax, ay, life, col) in &self.world.fx.afterimages {
            fill_rect_alpha(fb, ax as i32 - 9 + ox, ay as i32 - 22 + oy, 18, 20, col, life as u32 * 17);
        }
        for pk in &self.world.pickups {
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy;
            match pk.kind {
                crate::types::PickupKind::Coin => {
                    radial_glow(fb, x, y, 8, 0xFFD23F, 44);
                    draw_coin_icon(fb, x, y, self.world.tick);
                }
                crate::types::PickupKind::Heart => {
                    radial_glow(fb, x, y, 10, 0xFF5A8A, 60);
                    crate::sprites::draw_heart_potion_icon(fb, x - 5, y - 5);
                }
            }
        }

        for e in &self.world.enemies {
            if !e.alive {
                continue;
            }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            let hurt = e.hurt_flash > 0;
            let sp_key = match e.kind {
                EnemyKind::AshHusk => SpriteKey::AshHusk,
                EnemyKind::CenserWisp => SpriteKey::CenserWisp,
                EnemyKind::ShieldAcolyte => SpriteKey::ShieldAcolyte,
                EnemyKind::KilnBrute => SpriteKey::KilnBrute,
                EnemyKind::KilnWarden => SpriteKey::KilnWarden,
            };
            if !self.sprites.blit_bottom_center(sp_key, fb, ex, ey, !e.facing_right, hurt) {
                match e.kind {
                    EnemyKind::AshHusk => draw_ash_husk(fb, ex, ey, e.facing_right, hurt, self.world.tick),
                    EnemyKind::CenserWisp => draw_censer_wisp(fb, ex, ey, hurt, self.world.tick),
                    EnemyKind::ShieldAcolyte => draw_shield_acolyte(fb, ex, ey, e.facing_right, hurt, e.telegraph, self.world.tick),
                    EnemyKind::KilnBrute => draw_kiln_brute(fb, ex, ey, hurt, e.telegraph, self.world.tick),
                    EnemyKind::KilnWarden => draw_kiln_warden(fb, ex, ey, hurt, e.telegraph || e.stagger > 0, self.world.tick),
                }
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

        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let r = (pr.size / 2).max(2);
            draw_line(fb, x - (pr.vx * 1.9) as i32, y - (pr.vy * 1.9) as i32, x, y, 1, pr.color);
            radial_glow(fb, x, y, r + 6, pr.color, 64);
            fill_circle(fb, x, y, r + 1, INK);
            fill_circle(fb, x, y, r, pr.color);
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        if self.world.player.aiming && self.world.mode == Mode::Playing {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06081A, 128);
            // Shrinking bullet-time stamina ring telegraphing the 96-frame (1.6s) auto-fire window
            let rem = 96i32.saturating_sub(self.world.player.aim_ticks as i32);
            let ring_r = 15 + (rem * 16) / 96;
            let ring_col = if rem <= 24 { 0xFF7B47 } else { 0x7CF3FF };
            draw_ring(
                fb,
                self.world.player.px as i32 + ox,
                self.world.player.py as i32 - 12 + oy,
                ring_r,
                1,
                ring_col,
                195,
            );
            for b in &room.bumpers {
                draw_tarnished_bell(fb, b.x as i32 + ox, b.y as i32 + oy, b.r as i32, b.hit_flash, self.world.tick);
            }
            let (pts, bounce_pt) = self.simulate_aim_preview();
            for (i, &(px, py, post)) in pts.iter().enumerate() {
                let col = if post { 0xFFD23F } else { 0x9DEFFF };
                let r = if i % 2 == 0 { 2 } else { 1 };
                fill_circle_alpha(fb, px as i32 + ox, py as i32 + oy, r, col, if post { 245 } else { 220 });
            }
            if let Some((bx, by)) = bounce_pt {
                let marker_c = if self.world.player.spikes_out { 0xB8F8FF } else { 0xFFD23F };
                draw_ring(fb, bx as i32 + ox, by as i32 + oy, 7, 1, marker_c, 240);
                if self.world.player.spikes_out {
                    draw_line(fb, bx as i32 - 3 + ox, by as i32 - 3 + oy, bx as i32 + 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                    draw_line(fb, bx as i32 + 3 + ox, by as i32 - 3 + oy, bx as i32 - 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                }
            }
        }

        if self.world.mode != Mode::Dead {
            let hurt_blink = self.world.player.hurt_timer > 0 && (self.world.tick & 2) == 0;
            if !self.sprites.blit_bottom_center(
                SpriteKey::Cube,
                fb,
                self.world.player.px as i32 + ox,
                self.world.player.py as i32 + oy,
                !self.world.player.facing_right,
                hurt_blink,
            ) {
                draw_the_cube(
                    fb,
                    self.world.player.px as i32 + ox,
                    self.world.player.py as i32 + oy,
                    self.world.player.facing_right,
                    self.world.player.on_ground,
                    self.world.player.skating,
                    self.world.player.slide_timer > 0 || self.world.player.aiming,
                    self.world.player.is_heavy_launch || self.world.player.aiming,
                    self.world.player.spikes_out,
                    self.world.player.spike_face,
                    hurt_blink,
                    self.world.player.squash,
                    if self.world.player.aiming { 8 } else { self.world.player.shade_glint },
                    self.world.tick,
                );
            }
        }

        for pt in &self.world.fx.particles {
            let x = pt.x as i32 + ox;
            let y = pt.y as i32 + oy;
            if pt.size >= 3 {
                fill_circle_alpha(fb, x, y, pt.size / 2, pt.color, 220);
            } else {
                fill_rect(fb, x, y, pt.size, pt.size, pt.color);
            }
        }
        for &(swx, swy, life, col) in &self.world.fx.shockwaves {
            let r = (24 - life as i32).max(4) + 2;
            draw_ring(fb, swx as i32 + ox, swy as i32 + oy, r, 2, col, (life as u32 * 18).min(210));
        }
        for d in &self.world.fx.dmg_pops {
            draw_text_centered(fb, d.x as i32 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }

        draw_foreground_silhouettes(fb, b_info, self.world.cam_x, self.world.tick);
        apply_vignette_lut(fb, &self.vignette_lut, 0x05030B);
        #[cfg(debug_assertions)]
        if self.debug_overlay {
            let p = &self.world.player;
            let px = p.px as i32 + ox;
            let py = p.py as i32 + oy;
            stroke_rect(fb, px - 10, py - 24, 20, 24, 0x4DFF88);
            draw_line(
                fb,
                px,
                py - 12,
                px + (p.vx * 8.0) as i32,
                py - 12 + (p.vy * 8.0) as i32,
                1,
                0xFFE26A,
            );
            for e in &self.world.enemies {
                let ex = e.x as i32 + ox;
                let ey = e.y as i32 + oy;
                stroke_rect(fb, ex - 10, ey - 20, 20, 20, 0xFF4D6A);
            }
            for bar in &self.world.rooms[self.world.cur_room].barriers {
                if !bar.broken {
                    let bx = (bar.x - bar.w * 0.5) as i32 + ox;
                    let by = (bar.y - bar.h) as i32 + oy;
                    stroke_rect(fb, bx, by, bar.w as i32, bar.h as i32, 0x7CF3FF);
                }
            }
            let r = &self.world.rooms[self.world.cur_room];
            let hud = format!(
                "R{} {} ({:.0},{:.0}) V({:.1},{:.1}) {}",
                self.world.cur_room,
                r.key,
                p.px,
                p.py,
                p.vx,
                p.vy,
                if self.world.progress.spikes_unlocked { "SPK" } else { "---" }
            );
            fill_rect_alpha(fb, 4, 254, (hud.len() as i32 * 6) + 8, 12, 0x07040C, 210);
            draw_text_shadow(fb, 8, 256, &hud, 0x7CF3FF, 1);
        }
    }

    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 26;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_gothic_header(fb, 240, y0 - 13, name, 0xFFF2C2, 1, 2);
        fill_rect_alpha(fb, x0 - 4, y0 - 3, bw + 8, 12, 0x07040C, 215);
        stroke_rect(fb, x0 - 2, y0 - 1, bw + 4, 8, 0xFFE26A);
        if fill_w > 0 {
            fill_rect(fb, x0, y0, fill_w, 6, if hp <= max_hp / 2 { 0xFF3E4D } else { 0xC93845 });
            fill_rect(fb, x0, y0, fill_w, 2, 0xFFF2C2);
        }
        fill_circle(fb, x0 - 5, y0 + 3, 3, 0xFFE26A);
        fill_circle(fb, x0 + bw + 5, y0 + 3, 3, 0xFFE26A);
    }

    pub fn render(&mut self) {
        if matches!(self.world.mode, Mode::Title | Mode::ConfirmOverwrite) {
            let mut t_fb = std::mem::take(&mut self.fb);
            if t_fb.len() != SCREEN_W * SCREEN_H {
                t_fb.resize(SCREEN_W * SCREEN_H, 0);
            }
            self.render_title_screen(&mut t_fb);
            if self.world.fx.fade_alpha > 0 {
                fill_rect_alpha(&mut t_fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
            }
            self.draw_mouse_cursor(&mut t_fb);
            self.fb = t_fb;
            return;
        }
        if self.world.mode == Mode::DashTutorial {
            let mut tut_fb = std::mem::take(&mut self.fb);
            if tut_fb.len() != SCREEN_W * SCREEN_H {
                tut_fb.resize(SCREEN_W * SCREEN_H, 0);
            }
            self.render_dash_tutorial(&mut tut_fb);
            if self.world.fx.fade_alpha > 0 {
                fill_rect_alpha(&mut tut_fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
            }
            self.draw_mouse_cursor(&mut tut_fb);
            self.fb = tut_fb;
            return;
        }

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
                    if (0..SCREEN_W as i32).contains(&px_old) && (0..SCREEN_H as i32).contains(&py_old) {
                        self.fb[dst] = self.prev_room_fb[(py_old as usize) * SCREEN_W + (px_old as usize)];
                    } else {
                        let px_new = (x + off_x - tr.dx * SCREEN_W as i32).clamp(0, SCREEN_W as i32 - 1);
                        let py_new = (y + off_y - tr.dy * SCREEN_H as i32).clamp(0, SCREEN_H as i32 - 1);
                        self.fb[dst] = cur_buf[(py_new as usize) * SCREEN_W + (px_new as usize)];
                    }
                }
            }
        } else {
            self.fb.copy_from_slice(&cur_buf);
        }
        self.cur_room_fb = cur_buf;

        if matches!(self.world.mode, Mode::Paused | Mode::PauseMenu | Mode::StatsView) {
            let mut copy = std::mem::take(&mut self.fb);
            match self.world.mode {
                Mode::Paused => self.render_pause_map(&mut copy),
                Mode::PauseMenu => self.render_pause_menu(&mut copy),
                Mode::StatsView => self.render_stats_view(&mut copy),
                _ => {}
            }
            self.draw_mouse_cursor(&mut copy);
            self.fb = copy;
            return;
        }

        let live_pct = self.live_completion_pct();
        let fb = &mut self.fb;
        let mut hx = 14;
        for i in 0..self.world.progress.stats.max_hp.min(10) {
            let filled = i < self.world.player.hp;
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, if filled { 0x3BA8E8 } else { 0x1D1E2E });
            if filled {
                fill_circle(fb, hx - 1, 11, 2, 0x9DEFFF);
                put_px(fb, hx - 1, 10, 0xFFFFFF);
            }
            hx += 11;
        }
        for _ in 0..self.world.player.soul_hp.min(6) {
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, 0xFFD23F);
            put_px(fb, hx - 1, 10, 0xFFFFFF);
            hx += 11;
        }

        draw_coin_icon(fb, 14, 26, self.world.tick);
        draw_text_shadow(fb, 22, 22, &format!("{}", self.world.progress.gold), 0xFFD23F, 1);

        let air_ready = self.world.player.on_ground || self.world.player.clinging_wall != 0 || self.world.player.air_launches_left > 0;
        fill_circle(fb, 52, 26, 3, INK);
        fill_circle(fb, 52, 26, 2, if air_ready { 0x7CF3FF } else { 0x26293B });
        let dev = self.world.input.input_device;
        if self.world.player.skating {
            draw_text_shadow(fb, 62, 22, "Skating", 0x9DEFFF, 1);
        } else if self.world.progress.spikes_unlocked {
            let scol = if self.world.player.spikes_out { 0xFFFFFF } else { 0x6E859E };
            let sp_lbl = if self.world.player.spikes_out {
                "Spikes".to_string()
            } else {
                format!("{}:Spike", dev.spikes())
            };
            draw_text_shadow(fb, 62, 22, &sp_lbl, scol, 1);
        }

        // Top-right corner radar driven by real LDtk world coords (centered on current room!)
        let cur_r = &self.world.rooms[self.world.cur_room];
        let mm_x0 = SCREEN_W as i32 - 64;
        let mm_y0 = 8;
        let (mm_w, mm_h) = (56i32, 34i32);
        let cur_cx = cur_r.world_x as f32 + (cur_r.w as f32 * TILE as f32) * 0.5;
        let cur_cy = cur_r.world_y as f32 + (cur_r.h as f32 * TILE as f32) * 0.5;
        let mm_scale = 0.015f32;
        let pulse_exit = if (self.world.tick / 16) % 2 == 0 { 0xFFE27A } else { 0xFF8838 };
        fill_rect_alpha(fb, mm_x0, mm_y0, mm_w, mm_h, 0x07040E, 175);
        stroke_rect(fb, mm_x0, mm_y0, mm_w, mm_h, 0x4A4169);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let x0 = mm_x0 + mm_w / 2 + ((r.world_x as f32 - cur_cx) * mm_scale).round() as i32;
            let y0 = mm_y0 + mm_h / 2 + ((r.world_y as f32 - cur_cy) * mm_scale).round() as i32;
            let rw = ((r.w as f32 * TILE as f32) * mm_scale).round().max(4.0) as i32;
            let rh = ((r.h as f32 * TILE as f32) * mm_scale).round().max(3.0) as i32;
            // Clip strictly inside the radar interior (1px inset from border)
            let cx0 = x0.max(mm_x0 + 1);
            let cy0 = y0.max(mm_y0 + 1);
            let cx1 = (x0 + rw).min(mm_x0 + mm_w - 1);
            let cy1 = (y0 + rh).min(mm_y0 + mm_h - 1);
            if cx1 <= cx0 || cy1 <= cy0 {
                continue;
            }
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
            fill_rect(fb, cx0, cy0, cx1 - cx0, cy1 - cy0, col);
            // Tiny amber/cyan exit dots for any door leading to an unvisited room
            for d in &r.doors {
                let dest = &self.world.rooms[d.target_room];
                if !dest.visited {
                    let dot_col = if dest.shrine.is_some() { 0x62E8FF } else { pulse_exit };
                    let (dx, dy) = match d.side {
                        DoorSide::Left => (cx0 - 1, (cy0 + cy1) / 2),
                        DoorSide::Right => (cx1, (cy0 + cy1) / 2),
                        DoorSide::Up => ((cx0 + cx1) / 2, cy0 - 1),
                        DoorSide::Down => ((cx0 + cx1) / 2, cy1),
                    };
                    if dx > mm_x0 && dx < mm_x0 + mm_w - 1 && dy > mm_y0 && dy < mm_y0 + mm_h - 1 {
                        put_px(fb, dx, dy, dot_col);
                    }
                }
            }
        }

        if self.world.fx.boss_drop_timer == 0 && self.world.dialogue.is_none() && self.world.mode == Mode::Playing {
            let room = &self.world.rooms[self.world.cur_room];
            if let Some(boss) = self.world.enemies.iter().find(|e| e.alive && e.kind == EnemyKind::KilnWarden) {
                Self::draw_boss_bar_bottom(fb, room.boss_name, boss.hp, boss.max_hp);
            }
        }

        if self.world.fx.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            draw_gothic_header(fb, 240, 14, r.name, floor_biome(r.biome).mote_color, 1, 2);
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.fx.banner {
            fill_rect_alpha(fb, 96, 50, 288, 30, 0x090612, 224);
            stroke_rect(fb, 96, 50, 288, 30, 0x3D3554);
            fill_rect(fb, 96, 50, 288, 1, col);
            draw_text_centered(fb, 240, 56, t1, col, 1);
            draw_text_centered(fb, 240, 68, t2, 0xECFCFF, 1);
        }
        if let Some((biome_id, frames_left)) = self.world.fx.biome_card {
            let elapsed = 165u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 {
                (elapsed as u32 * 225) / 24
            } else if frames_left < 36 {
                (frames_left as u32 * 225) / 36
            } else {
                225
            };
            let b = floor_biome(biome_id);
            let cy = 88;
            fill_rect_alpha(fb, 0, cy - 22, SCREEN_W as i32, 46, 0x06040C, (alpha * 5) / 10);
            if alpha > 75 {
                fill_rect_alpha(fb, 130, cy - 16, 220, 1, b.mote_color, alpha / 2);
                draw_gothic_header(fb, 240, cy - 10, b.name, 0xF4F8FF, 2, 3);
                draw_text_centered(fb, 240, cy + 10, b.sub, b.mote_color, 1);
            }
        }

        // Mixed-case Dialogue Box with Cube / Ashton / Stele formatting!
        if let Some(ref dlg) = self.world.dialogue {
            let player_screen_y = self.world.player.py - self.world.cam_y;
            let by = if player_screen_y > 160.0 { 44 } else { SCREEN_H as i32 - 58 };
            let cur_sp = dlg.current_speaker();
            let is_stele = cur_sp == Speaker::Tablet && dlg.page_idx == 0;
            let border_c = match cur_sp {
                Speaker::Ashton => 0xE65C6E,
                Speaker::Tablet if is_stele => 0x9C8EC4,
                _ => 0x7CF3FF,
            };
            fill_rect_alpha(fb, 28, by, 424, 48, 0x07050E, 238);
            fill_rect(fb, 46, by, 388, 1, border_c);
            fill_rect(fb, 46, by + 47, 388, 1, border_c);

            if is_stele {
                draw_text_shadow(fb, 44, by + 6, "Carved Stele", 0xC8B8E8, 1);
                draw_wrapped_typewriter(fb, 44, by + 19, dlg.current_text(), dlg.char_idx, 390, 0xDCE6F7);
            } else {
                let rising = dlg.current_text().contains('?');
                if cur_sp == Speaker::Ashton {
                    draw_ashton_portrait(fb, 38, by + 10);
                } else {
                    draw_cube_portrait(fb, 38, by + 10, rising);
                }
                let (lbl, lcol) = match cur_sp {
                    Speaker::Ashton => ("Ashton", 0xFF8C9E),
                    Speaker::Merchant => ("Pilgrim Merchant", 0xFFE27A),
                    _ => ("The Cube", 0x7CF3FF),
                };
                draw_text_shadow(fb, 74, by + 6, lbl, lcol, 1);
                draw_wrapped_typewriter(fb, 74, by + 19, dlg.current_text(), dlg.char_idx, 358, 0xFFF7E0);
            }
            if dlg.is_page_done() && (self.world.tick / 14) % 2 == 0 {
                let adv = format!("{} >", dev.confirm());
                draw_text_shadow(fb, 396, by + 35, &adv, 0xFFD23F, 1);
            }
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08030B, 185);
                draw_gothic_header(fb, 240, 102, "MELTED", 0x9DEFFF, 2, 4);
                draw_text_centered(fb, 240, 128, "Classic Ashton prank.", 0xFFE26A, 1);
                let msg = format!("{}  Wake at Sanctuary", dev.confirm_pair());
                draw_text_centered(fb, 240, 150, &msg, 0x9C94B8, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08040E, 200);
                draw_gothic_header(fb, 240, 82, "ACT I COMPLETE", 0x9DEFFF, 2, 4);
                let secs = self.world.run_ticks / 60;
                draw_text_centered(fb, 240, 114, &format!("{}% explored   {}:{:02}", live_pct, secs / 60, secs % 60), 0xFFF2A6, 1);
                draw_text_centered(fb, 240, 134, "The Cube survived Ashton's kiln.", 0x7CF3FF, 1);
                let msg = format!("{}  Keep Exploring    {}  New Game", dev.confirm_pair(), dev.up());
                draw_text_centered(fb, 240, 162, &msg, 0xC8C0DE, 1);
            }
            _ => {}
        }

        if self.world.fx.fade_alpha > 0 {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fx.fade_alpha as u32);
        }
        Self::draw_mouse_cursor_raw(
            fb,
            self.world.input.input_device,
            self.world.input.mouse_visible,
            self.world.input.mouse_x,
            self.world.input.mouse_y,
            self.world.mode == Mode::Playing,
        );
    }

    /// Crisp pixel-art mouse cursor: icy pointer in menus, notched cyan reticle in gameplay.
    fn draw_mouse_cursor(&self, fb: &mut [u32]) {
        Self::draw_mouse_cursor_raw(
            fb,
            self.world.input.input_device,
            self.world.input.mouse_visible,
            self.world.input.mouse_x,
            self.world.input.mouse_y,
            self.world.mode == Mode::Playing,
        );
    }

    fn draw_mouse_cursor_raw(
        fb: &mut [u32],
        device: InputDevice,
        visible: bool,
        mouse_x: f32,
        mouse_y: f32,
        is_playing: bool,
    ) {
        if device != InputDevice::KeyboardMouse || !visible {
            return;
        }
        let mx = mouse_x as i32;
        let my = mouse_y as i32;
        if is_playing {
            // Subtle notched aim crosshair with dark outline for readability on snow or dark stone
            for &(dx, dy) in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
                put_px(fb, mx + dx, my + dy, 0x07050E);
            }
            put_px(fb, mx, my, 0xFFFFFF);
            for d in 3..=6 {
                put_px(fb, mx - d, my, 0x7CF3FF);
                put_px(fb, mx + d, my, 0x7CF3FF);
                put_px(fb, mx, my - d, 0x7CF3FF);
                put_px(fb, mx, my + d, 0x7CF3FF);
                put_px(fb, mx - d, my - 1, 0x07050E);
                put_px(fb, mx + d, my + 1, 0x07050E);
                put_px(fb, mx - 1, my - d, 0x07050E);
                put_px(fb, mx + 1, my + d, 0x07050E);
            }
        } else {
            // Classic 9×11 gothic-ice pixel pointer arrow (hot-spot at top-left pixel)
            const ARROW: &[&str] = &[
                "o........",
                "oo.......",
                "oWo......",
                "oCWo.....",
                "oCCWo....",
                "oCCCWo...",
                "oCCCCWo..",
                "oCCCCCWo.",
                "oCCooooo.",
                "oCo......",
                "oo.......",
            ];
            for (ry, row) in ARROW.iter().enumerate() {
                for (rx, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'o' => 0x090612,
                        b'W' => 0xECFCFF,
                        b'C' => 0x7CF3FF,
                        _ => continue,
                    };
                    put_px(fb, mx + rx as i32, my + ry as i32, col);
                }
            }
        }
    }

}
