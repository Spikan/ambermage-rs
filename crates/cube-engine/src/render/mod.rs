//! Crisp `480×270` 16-bit/32-bit Moody Twilight Gothic renderer for THE CUBE — Act I: The Ashen Belfry:
//! - True pixel-art twilight masonry, stained glass, warm lantern pools & Ashton cameo!
//! - Mixed-case dialogue box with Cube & Ashton portraits (word-wrapped, top-docked on floor)
//! - World Map & Corner Radar with **clear pulsing amber unexplored-exit stubs & room previews!**

use crate::art::{draw_biome_backdrop, draw_foreground_silhouettes, draw_room_tiles};
mod hud;
mod map;
mod menus;

use crate::font::{
    draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect,
    SCREEN_H, SCREEN_W,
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
    draw_ash_coffer, draw_ash_husk, draw_ashton, draw_censer_wisp, draw_cryo_font,
    draw_door_emblem, draw_gate_lever, draw_kiln_brute, draw_kiln_warden, draw_merchant,
    draw_pedestal, draw_rime_barrier, draw_rune_tablet, draw_shield_acolyte, draw_tarnished_bell,
};
use crate::types::Mode;
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;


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
                let msg = match dev {
                    crate::types::InputDevice::KeyboardMouse => "Hold Shift for Slick",
                    crate::types::InputDevice::Xbox => "Hold X for Slick",
                    crate::types::InputDevice::PlayStation => "Hold Square for Slick",
                    crate::types::InputDevice::Touch => "Hold Slick to slide",
                };
                draw_text_centered(fb, 88 + ox, 108 + oy, msg, 0x9DEFFF, 1);
            } else if (self.world.progress.seen_flags & (1 << 13)) == 0 {
                let msg = format!("[{}] Jump", dev.jump_wide());
                draw_text_centered(fb, 408 + ox, 188 + oy, &msg, 0x9DEFFF, 1);
            }
        } else if room.id == 1
            && (self.world.progress.seen_flags & (1 << 14)) == 0
            && self.world.player.px > 210.0
            && self.world.dialogue.is_none()
        {
            let msg = if self.has_power("aim_launch") {
                format!("Tap [{}] Tackle   Hold [{}] Aim", dev.dash(), dev.dash())
            } else {
                format!("Tap [{}] Tackle", dev.dash())
            };
            draw_text_centered(fb, 260 + ox, 178 + oy, &msg, 0xFFE27A, 1);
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
            // Velocity-aligned momentum trail (matches exact slope angle & jump arc!)
            let spd = self.world.player.vx.hypot(self.world.player.vy);
            if spd > 3.8 && !self.world.player.aiming {
                let (ux, uy) = if self.world.player.on_ground && self.world.player.visual_angle.abs() > 0.05 {
                    let sign = self.world.player.vx.signum();
                    (-self.world.player.visual_angle.cos() * sign, -self.world.player.visual_angle.sin() * sign)
                } else {
                    (-self.world.player.vx / spd, -self.world.player.vy / spd)
                };
                let px_n = -uy;
                let py_n = ux;
                let cx = self.world.player.px + ox as f32;
                let cy = self.world.player.py - 12.0 + oy as f32;
                let trail_len = (spd * 1.4).min(11.0);
                for (i, off) in [-6.0f32, 0.0, 6.0].iter().enumerate() {
                    let phase = ((self.world.tick as i32 * 2 + i as i32 * 5) % 9) as f32;
                    let sx = cx + px_n * *off + ux * (11.0 + phase);
                    let sy = cy + py_n * *off + uy * (11.0 + phase);
                    let ex = sx + ux * trail_len;
                    let ey = sy + uy * trail_len;
                    draw_line(
                        fb,
                        sx.round() as i32,
                        sy.round() as i32,
                        ex.round() as i32,
                        ey.round() as i32,
                        1,
                        if i == 1 { 0xE8FCFF } else { 0x9DEFFF },
                    );
                }
            }
            let hurt_blink = self.world.player.hurt_timer > 0 && (self.world.tick & 2) == 0;
            if !self.sprites.blit_bottom_center(
                SpriteKey::Cube,
                fb,
                self.world.player.px as i32 + ox,
                self.world.player.py as i32 + oy,
                !self.world.player.facing_right,
                hurt_blink,
            ) {
                crate::sprites::draw_the_cube_rotated(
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
                    self.world.player.visual_angle,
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

        let mut fb_tmp = std::mem::take(&mut self.fb);
        self.render_gameplay_hud(&mut fb_tmp);
        let fb = &mut fb_tmp;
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
        self.fb = fb_tmp;
    }

}
