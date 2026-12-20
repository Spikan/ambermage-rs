//! Clean rendering layer for Amber Mage Metroidvania:
//! parallax rooms, auto-tiles, Merchant NPC, Staff Slash crescent arc, biome-colored bullets,
//! stylized Biome Discovery Card, Title Screen (with EXIT), Pause Menu, Stats View, and World Map.

use crate::art::{draw_biome_backdrop, draw_room_tiles, draw_vignette};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::game::AmberGame;
use crate::items::{draw_coin_icon, draw_item_icon};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_amber_mage, draw_gargoyle, draw_hardhat, draw_iron_sentinel, draw_merchant,
    draw_pedestal, draw_pyro_archon, draw_slime, draw_solar_sovereign, draw_urn, draw_wisp,
};
use crate::types::{Mode, SlashDir};
use crate::world::{DoorSide, GateKind, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;

impl AmberGame {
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
        cam_x: i32,
        cam_y: i32,
        sx_off: i32,
        sy_off: i32,
    ) {
        let pulse = (self.world.tick / 12) % 2 == 0;
        let (frame_c, accent_c, glow_c) = match dest_kind {
            RoomKind::Boss => (0x7A1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x8F6519, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            _ => (0x4A4169, 0x7CF3FF, if pulse { 0xFFFFFF } else { 0x7CF3FF }),
        };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, ox, y - 4, 18, 72, 0x100B18);
                fill_rect(fb, ox, y - 2, 16, 68, frame_c);
                if open {
                    fill_rect(fb, ox, y + 2, 12, 60, 0x0A0812);
                    fill_rect(fb, ox + 12, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, ox + 18, y + 26, "<", glow_c, 1);
                } else {
                    fill_rect(fb, ox + 4, y + 2, 8, 60, accent_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 18 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y - 4, 18, 72, 0x100B18);
                fill_rect(fb, x + 2, y - 2, 16, 68, frame_c);
                if open {
                    fill_rect(fb, x + 6, y + 2, 12, 60, 0x0A0812);
                    fill_rect(fb, x + 4, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, x - 6, y + 26, ">", glow_c, 1);
                } else {
                    fill_rect(fb, x + 6, y + 2, 8, 60, accent_c);
                }
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                fill_rect(fb, x - 4, oy, 72, 28, 0x100B18);
                fill_rect(fb, x - 2, oy, 68, 26, frame_c);
                if open {
                    fill_rect(fb, x + 2, oy, 60, 22, 0x0A0812);
                    fill_rect(fb, x - 2, oy + 22, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 28, "^", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, oy + 16, 60, 6, accent_c);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x - 4, y - 2, 72, 34, 0x100B18);
                fill_rect(fb, x - 2, y, 68, 32, frame_c);
                if open {
                    fill_rect(fb, x + 2, y, 60, 6, glow_c);
                    fill_rect(fb, x + 2, y + 6, 60, 24, 0x0A0812);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, y, 60, 6, accent_c);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_gate_overlay(
        &self,
        fb: &mut [u32],
        room: &WorldRoom,
        side: DoorSide,
        kind: GateKind,
        cam_x: i32,
        cam_y: i32,
        sx_off: i32,
        sy_off: i32,
    ) {
        let col = kind.color();
        let bright = if (self.world.tick / 10) % 2 == 0 { 0xFFFFFF } else { col };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, 2 + ox, y, 14, 64, 0x100B18);
                fill_rect(fb, 4 + ox, y + 2, 10, 60, col);
                draw_text_shadow(fb, 18 + ox, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 16 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y, 14, 64, 0x100B18);
                fill_rect(fb, x + 2, y + 2, 10, 60, col);
                draw_text_shadow(fb, x - 40, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                fill_rect(fb, x, 18 + oy, 64, 14, 0x100B18);
                fill_rect(fb, x + 2, 20 + oy, 60, 10, col);
                if kind == GateKind::ThreeSeals {
                    for s in 0..3u8 {
                        let lit = (self.world.seals & (1u8 << s)) != 0;
                        fill_rect(fb, x + 10 + s as i32 * 18, 36 + oy, 8, 8, if lit { 0xFFD23F } else { 0x2D2440 });
                        stroke_rect(fb, x + 10 + s as i32 * 18, 36 + oy, 8, 8, if lit { 0xFFFFFF } else { 0x7A7096 });
                    }
                    draw_text_shadow(fb, x + 2, 48 + oy, "3 SEALS", bright, 1);
                } else {
                    draw_text_shadow(fb, x + 14, 36 + oy, kind.label(), bright, 1);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                fill_rect(fb, x, y - 2, 64, 10, 0x100B18);
                fill_rect(fb, x + 2, y, 60, 6, col);
                draw_text_shadow(fb, x + 6, y - 14, kind.label(), bright, 1);
            }
        }
    }

    pub(crate) fn render_room_to(&self, fb: &mut [u32]) {
        let sx_off = if self.world.shake > 0 { ((self.world.tick as i32 * 7) % 5) - 2 } else { 0 };
        let sy_off = if self.world.shake > 0 { ((self.world.tick as i32 * 13) % 5) - 2 } else { 0 };
        let cam_xi = self.world.cam_x.round() as i32;
        let cam_yi = self.world.cam_y.round() as i32;
        let ox = sx_off - cam_xi;
        let oy = sy_off - cam_yi;
        let room = &self.world.rooms[self.world.cur_room];
        let b_info = floor_biome(room.biome);

        // 1. Horizontal + vertical parallax biome backdrop!
        draw_biome_backdrop(fb, b_info, room.kind, self.world.tick, self.world.cam_x, self.world.cam_y, sx_off, sy_off);

        // 2. Flickering wall torches
        for &(tx, ty) in &room.torches {
            let flick = ((self.world.tick / 4 + tx as u32) % 3) as i32;
            fill_rect_alpha(fb, tx - 24 + ox, ty - 26 + oy, 48, 48, b_info.mote_color, 18 + flick as u32 * 4);
            fill_rect_alpha(fb, tx - 14 + ox, ty - 16 + oy, 28, 28, b_info.mote_color, 38 + flick as u32 * 8);
            fill_rect(fb, tx - 2 + ox, ty + oy, 4, 10, 0x4A3022);
            fill_rect(fb, tx - 3 + ox, ty - 6 - flick + oy, 6, 7 + flick, b_info.mote_color);
            fill_rect(fb, tx - 1 + ox, ty - 3 + oy, 2, 4, 0xFFF7B8);
        }
        for m in 0..12u32 {
            let mx = ((m * 41 + room.biome * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 20 - (((self.world.tick + m * 23) % 230) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 4.0) as i32;
            fill_rect_alpha(fb, mx + drift, my, 2, 2, b_info.mote_color, 95);
        }

        // 3. Textured auto-tiled masonry
        let down_open = !self.room_boss_locked() && self.side_locked_gate(DoorSide::Down).is_none();
        draw_room_tiles(fb, room, b_info, cam_xi, cam_yi, sx_off, sy_off, down_open, self.world.tick);

        // 4. Doors & gates
        let boss_lock = self.room_boss_locked();
        if room.door_l { self.draw_world_door(fb, room, DoorSide::Left, self.door_dest_kind(-1, 0), !boss_lock && self.side_locked_gate(DoorSide::Left).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_r { self.draw_world_door(fb, room, DoorSide::Right, self.door_dest_kind(1, 0), !boss_lock && self.side_locked_gate(DoorSide::Right).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_u { self.draw_world_door(fb, room, DoorSide::Up, self.door_dest_kind(0, -1), !boss_lock && self.side_locked_gate(DoorSide::Up).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_d { self.draw_world_door(fb, room, DoorSide::Down, self.door_dest_kind(0, 1), !boss_lock && self.side_locked_gate(DoorSide::Down).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if boss_lock {
            draw_text_shadow(fb, 206 + sx_off, 48 + sy_off, "BOSS SEALED", if (self.world.tick / 12) % 2 == 0 { 0xFF6B6B } else { 0xFFE26A }, 1);
        }
        for g in &room.gates {
            if !self.is_gate_unlocked(g.kind, g.flag_id) {
                self.draw_gate_overlay(fb, room, g.side, g.kind, cam_xi, cam_yi, sx_off, sy_off);
            }
        }

        // 5. Save Shrine beacon
        if let Some((shx, shy)) = room.shrine {
            let cx = shx as i32 + ox;
            let by = shy as i32 + oy;
            let bob = ((self.world.tick as f32 * 0.1).sin() * 3.0) as i32;
            fill_rect_alpha(fb, cx - 18, by - 46, 36, 46, 0x57E37A, 40);
            fill_rect(fb, cx - 10, by - 10, 20, 10, 0x263B3A);
            fill_rect(fb, cx - 12, by - 12, 24, 3, 0x57E37A);
            fill_rect(fb, cx - 5, by - 32 + bob, 10, 14, 0xB8FFCA);
            fill_rect(fb, cx - 3, by - 30 + bob, 6, 10, 0xFFFFFF);
            if (self.world.px - shx).abs() < 42.0 && (self.world.py - shy).abs() < 46.0 {
                draw_text_shadow(fb, cx - 45, by - 50, "UP: SAVE & REST", 0xB8FFCA, 1);
            }
        }

        // 6. Travelling Merchant NPC & warm rug!
        if let Some((mx, my)) = room.merchant {
            let cx = mx as i32 + ox;
            let by = my as i32 + oy;
            fill_rect(fb, cx - 14, by - 3, 108, 4, 0x9C2847);
            fill_rect(fb, cx - 12, by - 2, 104, 1, 0xFFD23F);
            draw_merchant(fb, cx, by - 2, self.world.tick);
        }

        // 7. Urns & Pedestals
        for u in &room.urns {
            if !u.broken { draw_urn(fb, u.x as i32 + ox, u.y as i32 + oy); }
        }
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + ox, p.y as i32 + oy, p.kind, p.price, self.world.gold, self.world.tick);
                if (self.world.px - p.x).abs() < 34.0 && (self.world.py - p.y).abs() < 48.0 {
                    let (label, desc, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.desc(), it.color()),
                        PedestalKind::HeartPotion => ("HEART POTION", "FULL HP", 0xFF5A8A),
                        PedestalKind::SoulOrb => ("SOUL SHIELD", "+2 BLUE SHIELDS", 0x5CEBFF),
                        PedestalKind::NovaFlask => ("NOVA FLASK", "FILL 3 NOVA PIPS", 0xFFD23F),
                    };
                    draw_text_shadow(fb, p.x as i32 - desc.len() as i32 * 3 + ox, p.y as i32 - 56 + oy, desc, 0xB8C6DB, 1);
                    draw_text_shadow(fb, p.x as i32 - label.len() as i32 * 3 + ox, p.y as i32 - 66 + oy, label, lcol, 1);
                    let prompt = if p.price > 0 {
                        if self.world.gold >= p.price { "UP: BUY" } else { "NEED GOLD" }
                    } else {
                        "UP: TAKE"
                    };
                    draw_text_shadow(fb, p.x as i32 - prompt.len() as i32 * 3 + ox, p.y as i32 - 76 + oy, prompt, 0xFFF2A6, 1);
                }
            }
        }

        // 8. Afterimages & Pickups
        for &(ax, ay, _fr, life) in &self.world.afterimages {
            fill_rect_alpha(fb, ax as i32 - 7 + ox, ay as i32 - 22 + oy, 14, 22, 0xFFB042, life as u32 * 18);
        }
        for pk in &self.world.pickups {
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy;
            match pk.kind {
                crate::types::PickupKind::Coin => draw_coin_icon(fb, x, y, self.world.tick),
                crate::types::PickupKind::Heart => {
                    fill_rect(fb, x - 4, y - 4, 8, 8, 0x170E1A);
                    fill_rect(fb, x - 3, y - 3, 6, 6, 0xFF5A8A);
                    put_px(fb, x - 2, y - 2, 0xFFFFFF);
                }
            }
        }

        // 9. Enemies (already inhabiting the room — ZERO wireframe spawn boxes!)
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            if e.is_elite {
                stroke_rect(fb, ex - 11, ey - 20, 22, 21, if (self.world.tick / 4) % 2 == 0 { 0xFFD23F } else { 0xFF4757 });
            }
            let ch = e.chill > 0 || self.world.chrono_slow > 0;
            match e.kind {
                EnemyKind::HardHat => draw_hardhat(fb, ex, ey, e.shielded, ch, e.telegraph, self.world.tick),
                EnemyKind::Gargoyle => {
                    if e.telegraph {
                        let dx = self.world.px - e.x;
                        let dy = (self.world.py - 11.0) - (e.y - 12.0);
                        for step in 1..10 {
                            let t = step as f32 / 10.0;
                            fill_rect(fb, (e.x + dx * t) as i32 + ox, (e.y - 12.0 + dy * t) as i32 + oy, 2, 2, 0xFFE26A);
                        }
                    }
                    draw_gargoyle(fb, ex, ey, self.world.px >= e.x, ch, e.telegraph);
                }
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, ch, self.world.tick),
                EnemyKind::HopSlime => draw_slime(fb, ex, ey, e.vy, ch, e.telegraph),
                EnemyKind::IronSentinel => {
                    draw_iron_sentinel(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFFE26A, 0xFF5A5A);
                }
                EnemyKind::PyroArchon => {
                    draw_pyro_archon(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFF4757, 0xFF7B29);
                }
                EnemyKind::SolarSovereign => {
                    draw_solar_sovereign(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                    self.draw_boss_bar(fb, e.hp, e.max_hp, 0xFFF2A6, 0xFFD23F);
                }
            }
            if !matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                fill_rect(fb, ex - 8, ey - 24, bw, 3, 0x101321);
                fill_rect(fb, ex - 8, ey - 24, fw, 3, 0xFF5A5A);
            }
        }

        // 10. Lightning arcs, damage pops & biome-colored projectiles!
        for a in &self.world.arcs {
            for s in 0..10 {
                let t = s as f32 / 10.0;
                let jit = if s % 2 == 0 { 2.0 } else { -2.0 };
                fill_rect(fb, (a.x0 + (a.x1 - a.x0) * t) as i32 + ox, (a.y0 + (a.y1 - a.y0) * t + jit) as i32 + oy, 2, 2, 0x6EF7FF);
            }
        }
        for d in &self.world.dmg_pops {
            draw_text_shadow(fb, d.x as i32 - d.text.len() as i32 * 3 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let sz = pr.size;
            fill_rect(fb, x - sz / 2 - 1, y - sz / 2 - 1, sz + 2, sz + 2, 0x170E1A);
            fill_rect(fb, x - sz / 2, y - sz / 2, sz, sz, pr.color);
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        // 11. Amber Mage + Staff Slash crescent arc!
        if self.world.mode != Mode::Dead {
            let charge_lv = if self.world.charge_ticks >= 44 { 2 } else if self.world.charge_ticks >= 16 { 1 } else { 0 };
            draw_amber_mage(
                fb,
                self.world.px as i32 + ox,
                self.world.py as i32 + oy,
                self.world.facing_right,
                self.world.on_ground,
                self.world.vx.abs() > 0.2,
                self.world.dash_timer > 0,
                self.world.cast_anim > 0 || self.world.slash.is_some(),
                self.world.hurt_timer > 0 && (self.world.tick & 2) == 0,
                charge_lv,
                self.world.tick,
            );
            if let Some(ref sl) = self.world.slash {
                let (bx, by, bw, bh) = match sl.dir {
                    SlashDir::Right => (self.world.px as i32 + 6, self.world.py as i32 - 26, 28, 22),
                    SlashDir::Left => (self.world.px as i32 - 34, self.world.py as i32 - 26, 28, 22),
                    SlashDir::Up => (self.world.px as i32 - 14, self.world.py as i32 - 48, 28, 24),
                    SlashDir::Down => (self.world.px as i32 - 14, self.world.py as i32 - 2, 28, 24),
                };
                let c_outer = if self.world.stats.frost_level > 0 { 0x6CE4FF } else if self.world.stats.chain_level > 0 { 0xFFD23F } else { 0xFF9F43 };
                let alpha = (sl.timer as u32 * 30).min(210);
                fill_rect_alpha(fb, bx + ox, by + oy, bw, bh, c_outer, alpha / 2);
                stroke_rect(fb, bx + 2 + ox, by + 2 + oy, bw - 4, bh - 4, 0xFFF7E0);
            }
            let n = self.world.stats.shield_orbs;
            let base_ang = self.world.tick as f32 * 0.09;
            for i in 0..n {
                let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
                let orx = (self.world.px + ang.cos() * 26.0) as i32 + ox;
                let ory = (self.world.py - 12.0 + ang.sin() * 26.0) as i32 + oy;
                fill_rect(fb, orx - 4, ory - 4, 8, 8, 0x170E1A);
                fill_rect(fb, orx - 3, ory - 3, 6, 6, 0x57E37A);
                put_px(fb, orx - 1, ory - 1, 0xE8FFE8);
            }
        }

        for pt in &self.world.particles {
            fill_rect(fb, pt.x as i32 + ox, pt.y as i32 + oy, pt.size, pt.size, pt.color);
        }
        for &(swx, swy, life, col) in &self.world.shockwaves {
            let r = (22 - life as i32).max(4) + 2;
            stroke_rect(fb, swx as i32 - r + ox, swy as i32 - r + oy, r * 2, r * 2, col);
        }
        if self.world.muzzle_flash > 0 && self.world.mode != Mode::Dead {
            let dir = if self.world.facing_right { 1 } else { -1 };
            let mx = self.world.px as i32 + dir * 13 + ox;
            let my = self.world.py as i32 - 14 + oy;
            let sz = 4 + self.world.muzzle_flash as i32 * 2;
            fill_rect_alpha(fb, mx - sz / 2, my - sz / 2, sz, sz, 0xFFF2A6, 175);
            fill_rect(fb, mx - 2, my - 2, 4, 4, 0xFFFFFF);
        }
        draw_vignette(fb);
    }

    fn draw_boss_bar(&self, fb: &mut [u32], hp: i32, max_hp: i32, rim: u32, fill: u32) {
        let max_h = 90;
        let fill_h = ((hp.max(0) * max_h) / max_hp.max(1)).min(max_h);
        fill_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, 0x101321);
        stroke_rect(fb, SCREEN_W as i32 - 22, 64, 10, max_h + 4, rim);
        fill_rect(fb, SCREEN_W as i32 - 20, 66 + (max_h - fill_h), 6, fill_h, if hp <= max_hp / 2 { 0xFF2E4C } else { fill });
    }

    pub fn render(&mut self) {
        let mut cur_buf = std::mem::take(&mut self.cur_room_fb);
        if cur_buf.len() != SCREEN_W * SCREEN_H { cur_buf.resize(SCREEN_W * SCREEN_H, 0); }
        self.render_room_to(&mut cur_buf);

        if let Some(ref tr) = self.transition {
            let p = (tr.frame as f32) / (TRANS_FRAMES as f32);
            let ease = 1.0 - (1.0 - p) * (1.0 - p);
            let off_x = (tr.dx as f32 * SCREEN_W as f32 * ease) as i32;
            let off_y = (tr.dy as f32 * SCREEN_H as f32 * ease) as i32;
            for y in 0..SCREEN_H as i32 {
                for x in 0..SCREEN_W as i32 {
                    let px_old = x + off_x;
                    let py_old = y + off_y;
                    let dst = (y as usize) * SCREEN_W + (x as usize);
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

        if self.world.mode == Mode::Title {
            let mut title_fb = vec![0u32; SCREEN_W * SCREEN_H];
            self.render_title_screen(&mut title_fb);
            self.fb = title_fb;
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

        let fb = &mut self.fb;
        fill_rect_alpha(fb, 6, 4, 386, 22, 0x0B0814, 190);
        stroke_rect(fb, 6, 4, 386, 22, 0xFFB042);
        let mut pip_x = 12;
        for i in 0..self.world.stats.max_hp.min(12) {
            let col = if i < self.world.hp { 0xFFB042 } else { 0x261B33 };
            fill_rect(fb, pip_x, 9, 5, 11, col);
            if i < self.world.hp { put_px(fb, pip_x + 1, 10, 0xFFF2A6); }
            pip_x += 7;
        }
        for _ in 0..self.world.soul_hp.min(4) {
            fill_rect(fb, pip_x, 9, 5, 11, 0x38D1FF);
            put_px(fb, pip_x + 1, 10, 0xFFFFFF);
            pip_x += 7;
        }
        let ix = pip_x.max(108) + 4;
        draw_coin_icon(fb, ix + 2, 14, self.world.tick);
        draw_text_shadow(fb, ix + 10, 11, &format!("{}", self.world.gold), 0xFFD23F, 1);
        draw_text_shadow(fb, ix + 34, 11, &format!("S:{}/3", self.world.seals_count()), 0xFFF2A6, 1);
        let sp_x = ix + 72;
        draw_text_shadow(fb, sp_x, 11, "SP", 0xFFF2A6, 1);
        for k in 0..3u8 {
            let px = sp_x + 15 + k as i32 * 8;
            let filled = k < self.world.spell_charges;
            fill_rect(fb, px, 10, 6, 9, if filled { 0xFFD23F } else { 0x2A203A });
            if !filled && k == self.world.spell_charges && self.world.nova_soul > 0 {
                let ph = ((self.world.nova_soul as i32 * 7) / 10).max(1);
                fill_rect(fb, px + 1, 18 - ph, 4, ph, 0xA8842C);
            }
            stroke_rect(fb, px, 10, 6, 9, if filled { 0xFFE26A } else { 0x4A4169 });
        }
        draw_text_shadow(fb, sp_x + 42, 11, "START:MENU", 0x7CF3FF, 1);

        // Mini-map top-right
        let mm_x = SCREEN_W as i32 - 64;
        let mm_y = 6;
        fill_rect_alpha(fb, mm_x - 4, mm_y - 2, 62, 42, 0x0B0814, 190);
        stroke_rect(fb, mm_x - 4, mm_y - 2, 62, 42, 0x6A618F);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited { continue; }
            let rx = mm_x + (r.gx + 3) * 7;
            let ry = mm_y + (r.gy + 3) * 6;
            let col = if ri == self.world.cur_room {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF5A5A
            } else if r.shrine.is_some() {
                0x57E37A
            } else if r.pedestals.iter().any(|p| !p.taken) {
                0xFFE26A
            } else {
                0x7CF3FF
            };
            fill_rect(fb, rx, ry, 5, 4, col);
        }

        if self.world.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            let lbl = r.name;
            fill_rect_alpha(fb, 140, 30, 200, 14, 0x090612, 165);
            draw_text_shadow(fb, 240 - lbl.len() as i32 * 3, 33, lbl, floor_biome(r.biome).mote_color, 1);
        }
        for (idx, &it) in self.world.items.iter().take(18).enumerate() {
            draw_item_icon(fb, 8 + idx as i32 * 12, 32, it);
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.banner {
            fill_rect_alpha(fb, 108, 50, 264, 32, 0x0B0814, 214);
            stroke_rect(fb, 108, 50, 264, 32, col);
            draw_text_shadow(fb, 240 - t1.len() as i32 * 3, 56, t1, col, 1);
            draw_text_shadow(fb, 240 - t2.len() as i32 * 3, 68, t2, 0xECFCFF, 1);
        }
        if let Some((biome_id, frames_left)) = self.world.biome_card {
            let elapsed = 180u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 {
                (elapsed as u32 * 220) / 24
            } else if frames_left < 36 {
                (frames_left as u32 * 220) / 36
            } else {
                220
            };
            let b = floor_biome(biome_id);
            let cy = 86;
            fill_rect_alpha(fb, 24, cy - 26, SCREEN_W as i32 - 48, 56, 0x07050E, (alpha * 7) / 10);
            let line_w = ((alpha * 256) / 220) as i32;
            let lx = 240 - line_w / 2;
            fill_rect_alpha(fb, lx, cy - 18, line_w, 2, b.mote_color, alpha);
            fill_rect_alpha(fb, lx, cy + 22, line_w, 2, b.mote_color, alpha);
            if line_w > 40 {
                fill_rect_alpha(fb, 238, cy - 20, 4, 5, 0xFFF7B8, alpha);
                fill_rect_alpha(fb, 238, cy + 20, 4, 5, 0xFFF7B8, alpha);
            }
            if alpha > 75 {
                draw_text_shadow(fb, 240 - b.name.len() as i32 * 6, cy - 10, b.name, 0xFFF7E0, 2);
                draw_text_shadow(fb, 240 - b.sub.len() as i32 * 3, cy + 10, b.sub, b.mote_color, 1);
            }
        }
        if self.world.boss_intro > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            fill_rect_alpha(fb, 0, 74, SCREEN_W as i32, 116, 0x09040C, 224);
            fill_rect(fb, 0, 74, SCREEN_W as i32, 3, 0xFFD23F);
            fill_rect(fb, 0, 187, SCREEN_W as i32, 3, 0xFFD23F);
            draw_amber_mage(fb, 110, 164, true, true, false, false, true, false, 2, self.world.tick);
            draw_text_shadow(fb, 226, 120, "VS", 0xFFD23F, 3);
            match r.spawns.first().map(|s| s.kind) {
                Some(EnemyKind::SolarSovereign) => draw_solar_sovereign(fb, 368, 134, false, false, true, self.world.tick),
                Some(EnemyKind::PyroArchon) => draw_pyro_archon(fb, 368, 134, false, false, true, self.world.tick),
                _ => draw_iron_sentinel(fb, 368, 168, false, false, true, self.world.tick),
            }
            draw_text_shadow(fb, 66, 86, "AMBER MAGE", 0xFFB042, 1);
            draw_text_shadow(fb, 300, 86, r.boss_name, 0xFFF2A6, 1);
        }
        if self.show_debug {
            let cx = self.world.cam_x.round() as i32;
            let cy = self.world.cam_y.round() as i32;
            stroke_rect(fb, self.world.px as i32 - 6 - cx, self.world.py as i32 - 22 - cy, 12, 22, 0x00FF88);
            draw_text(
                fb,
                8,
                SCREEN_H as i32 - 12,
                &format!("ROOM:{} GOLD:{} SOUL:{}/10 SEALS:{}/3 GATES:{:06b}", self.world.cur_room, self.world.gold, self.world.nova_soul, self.world.seals_count(), self.world.gates_open),
                0x88FFCC,
                1,
            );
        }
        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 100, 86, 280, 92, 0x0B0814, 224);
                stroke_rect(fb, 100, 86, 280, 92, 0xFF5A5A);
                draw_text_shadow(fb, 148, 100, "FALL OF MAGE", 0xFF7B7B, 2);
                draw_text_shadow(fb, 128, 126, &format!("SEALS {}/3  |  DEATHS {}  |  RELICS {}", self.world.seals_count(), self.world.deaths, self.world.items.len()), 0xFFE26A, 1);
                draw_text_shadow(fb, 120, 148, "ENTER/A: RESPAWN AT LAST SHRINE", 0x7CF3FF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 84, 70, 312, 118, 0x0B0814, 232);
                stroke_rect(fb, 84, 70, 312, 118, 0xFFD23F);
                draw_text_shadow(fb, 168, 84, "VICTORY!", 0xFFD23F, 3);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 126, 116, &format!("COMPLETION {}%  ·  TIME {}:{:02}", self.meta.completion_pct(self.world.rooms.len()), secs / 60, secs % 60), 0xFFF2A6, 1);
                draw_text_shadow(fb, 128, 132, &format!("RELICS {}  |  DEATHS {}  |  WINS {}", self.world.items.len(), self.world.deaths, self.meta.wins), 0x9EFFE2, 1);
                draw_text_shadow(fb, 108, 158, "ENTER/A: ROAM WORLD   |   UP: NEW GAME", 0x7CF3FF, 1);
            }
            _ => {}
        }
    }

    fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 224);
        stroke_rect(fb, 20, 14, 440, 242, 0xFFB042);
        draw_text_shadow(fb, 34, 24, "WORLD MAP", 0xFFB042, 2);
        let pct = self.meta.completion_pct(self.world.rooms.len());
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(fb, 234, 26, &format!("SEALS {}/3   {}%   TIME {}:{:02}", self.world.seals_count(), pct, secs / 60, secs % 60), 0xFFE26A, 1);

        let (ox, oy, step_x, step_y) = (200, 132, 34, 26);
        for (i, r) in self.world.rooms.iter().enumerate() {
            let rx = ox + r.gx * step_x;
            let ry = oy + r.gy * step_y;
            if !r.visited {
                stroke_rect(fb, rx, ry, 24, 16, 0x262038);
                continue;
            }
            let b_col = match r.biome {
                1 => 0x5B4C8C,
                2 => 0x2D8E9B,
                3 => 0xB58D54,
                4 => 0xC44932,
                _ => 0xE6C46A,
            };
            if r.door_r { fill_rect(fb, rx + 24, ry + 6, 10, 4, 0x8A82A6); }
            if r.door_d { fill_rect(fb, rx + 10, ry + 16, 4, 10, 0x8A82A6); }
            fill_rect(fb, rx, ry, 24, 16, b_col);
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF4757
            } else if r.shrine.is_some() {
                0x57E37A
            } else {
                0x1B162B
            };
            stroke_rect(fb, rx, ry, 24, 16, border);
            if r.shrine.is_some() {
                draw_text(fb, rx + 9, ry + 5, "S", 0xB8FFCA, 1);
            } else if r.kind == RoomKind::Boss {
                let done = r.boss_id.map(|bid| (self.world.bosses_defeated & (1u8 << bid)) != 0).unwrap_or(false);
                draw_text(fb, rx + 9, ry + 5, if done { "V" } else { "B" }, if done { 0xFFD23F } else { 0xFFFFFF }, 1);
            } else if r.pedestals.iter().any(|p| !p.taken && p.price == 0) {
                fill_rect(fb, rx + 9, ry + 5, 6, 6, 0xFFE26A);
            }
        }
        let cur = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 34, 212, &format!("LOCATION: {}  ({})", cur.name, floor_biome(cur.biome).name), 0x7CF3FF, 1);
        draw_text_shadow(fb, 34, 226, &format!("RELICS ({}):  GOLD: {}   DEATHS: {}", self.world.items.len(), self.world.gold, self.world.deaths), 0xECFCFF, 1);
        for (i, &it) in self.world.items.iter().enumerate() {
            draw_item_icon(fb, 34 + i as i32 * 13, 238, it);
        }
        draw_text_shadow(fb, 294, 240, "B/START: MENU  TAB/SEL: CLOSE", 0x9C94B8, 1);
    }

    fn render_title_screen(&self, fb: &mut [u32]) {
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 150 {
                (11 + t / 6, 8 + t / 12, 27 + t / 9)
            } else {
                let h = t - 150;
                (36 + h / 2, 20 + h / 5, 43 - (h / 4).min(24))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
        for s in 0..46u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 128) as i32 + 4;
            let blink = ((self.world.tick / 14 + s * 3) % 5) == 0;
            put_px(fb, sx, sy, if blink { 0xFFF7B8 } else if s % 3 == 0 { 0x9DEFFF } else { 0x6F6594 });
        }
        fill_rect_alpha(fb, 192, 44, 96, 96, 0xFFB042, 28);
        fill_rect_alpha(fb, 206, 58, 68, 68, 0xFFE26A, 48);
        fill_rect(fb, 216, 68, 48, 48, 0xFFF2C2);

        let (castle, castle_hi) = (0x161024, 0x2B2042);
        fill_rect(fb, 0, 148, 128, 90, castle);
        fill_rect(fb, 352, 148, 128, 90, castle);
        for &(tx, th) in &[(24, 96), (72, 118), (382, 118), (432, 96)] {
            fill_rect(fb, tx, 232 - th, 28, th, castle);
            fill_rect(fb, tx + 2, 232 - th, 4, th, castle_hi);
            for r in 0..16i32 { fill_rect(fb, tx + 13 - r / 2, 232 - th - 16 + r, r + 2, 1, castle); }
            let wcol = if (self.world.tick / 20 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xE86318 };
            fill_rect(fb, tx + 11, 232 - th + 18, 6, 10, wcol);
            fill_rect(fb, tx + 11, 232 - th + 42, 6, 10, wcol);
        }
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x1B142B);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 4, 0x675C8E);
        for &fx in &[156, 324] {
            let fl = ((self.world.tick / 4 + fx as u32) % 3) as i32;
            fill_rect_alpha(fb, fx - 16, 194, 32, 32, 0xFF8838, 42 + fl as u32 * 8);
            fill_rect(fb, fx - 5, 214, 10, 10, 0x4A3A4F);
            fill_rect(fb, fx - 4, 206 - fl, 8, 9 + fl, 0xFF6B2B);
            fill_rect(fb, fx - 2, 209, 4, 5, 0xFFF7B8);
        }
        for m in 0..16u32 {
            let ex = ((m * 31 + 14) % (SCREEN_W as u32 - 20)) as i32 + 10;
            let ey = 230 - (((self.world.tick + m * 19) % 210) as i32);
            fill_rect_alpha(fb, ex, ey, 2, 2, if m % 2 == 0 { 0xFFD23F } else { 0xFF7B29 }, 135);
        }
        draw_amber_mage(fb, 240, 224, true, true, false, false, (self.world.tick / 45) % 2 == 0, false, 2, self.world.tick);
        draw_text_shadow(fb, 114, 22, "AMBER MAGE", 0xFFB042, 4);
        fill_rect(fb, 132, 56, 216, 2, 0xFFD23F);
        draw_text_shadow(fb, 166, 63, "CITADEL OF THE SEALS", 0xFFF2C2, 1);

        let labels: &[&str] = if self.meta.has_save {
            &["CONTINUE", "NEW GAME", "CONTROLS", "EXIT"]
        } else {
            &["NEW GAME", "CONTROLS", "EXIT"]
        };
        let box_h = labels.len() as i32 * 16 + 18;
        fill_rect_alpha(fb, 164, 108, 152, box_h, 0x0B0814, 208);
        stroke_rect(fb, 164, 108, 152, box_h, 0xFFB042);
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.title_cursor;
            let y = 118 + i as i32 * 16;
            if sel {
                fill_rect_alpha(fb, 170, y - 2, 140, 13, 0xFFB042, 65);
                draw_text_shadow(fb, 180, y, ">", 0xFFF2A6, 1);
            }
            draw_text_shadow(fb, 194, y, lbl, if sel { 0xFFF7B8 } else { 0xB8C6DB }, 1);
        }
        if self.meta.has_save {
            let st = format!("SAVE {}%  ·  SEALS {}/3  ·  RELICS {}", self.meta.completion_pct(self.world.rooms.len()), self.meta.seals_count(), self.meta.items_count());
            draw_text_shadow(fb, 240 - st.len() as i32 * 3, 242, &st, 0xFFD23F, 1);
        } else {
            draw_text_shadow(fb, 136, 242, "UP/DOWN: SELECT   ENTER/Z: CONFIRM", 0xC8D4E8, 1);
        }
        if self.world.show_controls {
            fill_rect_alpha(fb, 52, 74, 376, 148, 0x090612, 240);
            stroke_rect(fb, 52, 74, 376, 148, 0x7CF3FF);
            draw_text_shadow(fb, 198, 86, "CONTROLS", 0x7CF3FF, 2);
            draw_text_shadow(fb, 70, 114, "MOVE / AIM    : ARROWS / WASD / D-PAD", 0xECFCFF, 1);
            draw_text_shadow(fb, 70, 128, "JUMP          : Z / SPACE / CROSS", 0xECFCFF, 1);
            draw_text_shadow(fb, 70, 142, "CAST (CHARGE) : X / J / SQUARE", 0xECFCFF, 1);
            draw_text_shadow(fb, 70, 156, "STAFF SLASH   : C / L / TRIANGLE (DOWN=POGO!)", 0xFFD23F, 1);
            draw_text_shadow(fb, 70, 170, "DASH / NOVA   : SHIFT / R1  |  Q / E / L1", 0xFFB042, 1);
            draw_text_shadow(fb, 70, 184, "MENU / MAP    : ENTER/START | TAB/P/SELECT", 0x57E37A, 1);
            draw_text_shadow(fb, 70, 198, "SAVE / BUY    : UP AT SHRINE, SHOP, RELIC", 0xFFE26A, 1);
            draw_text_shadow(fb, 168, 210, "PRESS ANY KEY TO CLOSE", 0x9C94B8, 1);
        }
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 196);
        fill_rect_alpha(fb, 128, 44, 224, 178, 0x0B0814, 238);
        stroke_rect(fb, 128, 44, 224, 178, 0xFFB042);
        draw_text_shadow(fb, 196, 56, "PAUSED", 0xFFB042, 2);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 240 - room.name.len() as i32 * 3, 76, room.name, 0x7CF3FF, 1);

        let music_lbl = if self.audio.music_enabled { "MUSIC: ON" } else { "MUSIC: OFF" };
        let items = ["RESUME", "WORLD MAP", "RELICS & STATS", music_lbl, "RESPAWN AT SHRINE", "TITLE SCREEN"];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 96 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 140, y - 3, 200, 14, 0xFFB042, 68);
                draw_text_shadow(fb, 148, y, ">", 0xFFF2A6, 1);
            }
            draw_text_shadow(fb, 162, y, lbl, if sel { 0xFFF7B8 } else { 0xC8D4E8 }, 1);
        }
        draw_text_shadow(fb, 140, 206, "B: BACK  SEL/TAB: MAP  Z: OK", 0x9C94B8, 1);
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 228);
        stroke_rect(fb, 28, 18, 424, 234, 0x7CF3FF);
        draw_text_shadow(fb, 42, 28, "RELICS & STATS", 0x7CF3FF, 2);
        let s = &self.world.stats;
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(
            fb,
            42,
            52,
            &format!("HP {}/{}  DMG {}  CD {}  JUMPS {}  GOLD {}  TIME {}:{:02}", self.world.hp, s.max_hp, s.damage, s.fire_cooldown, 1 + s.air_jumps, self.world.gold, secs / 60, secs % 60),
            0xFFE26A,
            1,
        );
        if self.world.items.is_empty() {
            draw_text_shadow(fb, 148, 118, "NO RELICS COLLECTED YET", 0x9C94B8, 1);
            draw_text_shadow(fb, 116, 134, "HEAD EAST TO FACE THE IRON SENTINEL!", 0xFFB042, 1);
        } else {
            for (i, &it) in self.world.items.iter().take(10).enumerate() {
                let y = 72 + i as i32 * 16;
                draw_item_icon(fb, 42, y - 1, it);
                draw_text_shadow(fb, 58, y, it.name(), it.color(), 1);
                draw_text_shadow(fb, 198, y, it.desc(), 0xC8D4E8, 1);
            }
        }
        draw_text_shadow(fb, 148, 236, "B/ENTER: BACK   SELECT/TAB: MAP", 0x9C94B8, 1);
    }
}
