//! Moody atmospheric rendering layer for THE CUBE:
//! - Glossy cyan Cube in black sunglasses contrasting warm gothic stone & torches
//! - Crystal Bumpers, cracked Crystal Walls, 45° Ice Prisms, Rune Tablets
//! - Smooth radial lighting, circular shockwaves, glowing projectiles
//! - Minimalist corner HUD + live bounce-combo badge + bottom Boss HP bar
//! - Rising-inflection Dialogue Box with Cube portrait & smooth fade curtains
//! - Cinematic twilight Title Screen (`THE CUBE`) with overwrite confirmation!

use crate::art::{draw_biome_backdrop, draw_room_tiles, draw_vignette};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::game::AmberGame;
use crate::gfx::{draw_ring, fill_circle, fill_circle_alpha, fill_ellipse_alpha, draw_line, radial_glow};
use crate::items::{draw_coin_icon, draw_item_icon};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_bumper, draw_crystal_wall, draw_cube_portrait, draw_door_emblem, draw_gargoyle,
    draw_hardhat, draw_iron_sentinel, draw_merchant, draw_pedestal, draw_rune_tablet,
    draw_save_shrine, draw_slime, draw_the_cube, draw_urn, draw_wisp,
};
use crate::types::{Mode, Speaker};
use crate::world::{DoorSide, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;

impl AmberGame {
    pub(crate) fn render_room_into_prev(&mut self) {
        let mut buf = std::mem::take(&mut self.prev_room_fb);
        if buf.len() != SCREEN_W * SCREEN_H { buf.resize(SCREEN_W * SCREEN_H, 0); }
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
            RoomKind::Boss => (0x6B1828, 0xFF4757, if pulse { 0xFF2E4C } else { 0xFF9F43 }),
            RoomKind::Treasure => (0x7D581B, 0xFFE26A, if pulse { 0xFFF7B8 } else { 0xFFB042 }),
            _ => (0x3D355C, 0x7CF3FF, if pulse { 0xE6FCFF } else { 0x62C8E8 }),
        };
        let ox = sx_off - cam_x;
        let oy = sy_off - cam_y;
        match side {
            DoorSide::Left => {
                let y = room.door_l_row as i32 * TILE + oy;
                fill_rect(fb, ox, y - 4, 18, 72, INK);
                fill_rect(fb, ox, y - 2, 16, 68, frame_c);
                if open {
                    radial_glow(fb, ox + 10, y + 32, 24, accent_c, 34);
                    fill_rect(fb, ox, y + 2, 12, 60, 0x07040C);
                    fill_rect(fb, ox + 12, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, ox + 18, y + 26, "<", glow_c, 1);
                } else {
                    fill_rect(fb, ox + 4, y + 2, 8, 60, accent_c);
                }
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 18 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                fill_rect(fb, x, y - 4, 18, 72, INK);
                fill_rect(fb, x + 2, y - 2, 16, 68, frame_c);
                if open {
                    radial_glow(fb, x + 8, y + 32, 24, accent_c, 34);
                    fill_rect(fb, x + 6, y + 2, 12, 60, 0x07040C);
                    fill_rect(fb, x + 4, y + 2, 2, 60, accent_c);
                    draw_text_shadow(fb, x - 6, y + 26, ">", glow_c, 1);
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
                if open {
                    radial_glow(fb, x + 32, oy + 14, 24, accent_c, 30);
                    fill_rect(fb, x + 2, oy, 60, 20, 0x07040C);
                    fill_rect(fb, x - 2, oy + 20, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 26, "^", glow_c, 1);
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
                if open {
                    fill_rect(fb, x + 2, y + 2, 60, 3, glow_c);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                }
            }
        }
    }

    fn door_dest_kind(&self, dx: i32, dy: i32) -> RoomKind {
        let cur = &self.world.rooms[self.world.cur_room];
        self.world.rooms.iter()
            .find(|r| r.gx == cur.gx + dx && r.gy == cur.gy + dy)
            .map(|r| r.kind)
            .unwrap_or(RoomKind::Combat)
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

        // 1. Parallax biome backdrop with moody volumetric god-rays!
        draw_biome_backdrop(fb, b_info, room.kind, self.world.tick, self.world.cam_x, self.world.cam_y, sx_off, sy_off);

        // 2. Atmospheric wall torches
        for &(tx, ty) in &room.torches {
            let flick = ((self.world.tick as f32 * 0.35 + tx as f32).sin() * 2.0) as i32;
            radial_glow(fb, tx + ox, ty - 4 + oy, 42 + flick * 2, b_info.mote_color, 58 + (flick.max(0) as u32 * 8));
            fill_rect(fb, tx - 3 + ox, ty + 1 + oy, 6, 3, INK);
            fill_rect(fb, tx - 2 + ox, ty + 3 + oy, 4, 8, 0x3D2A24);
            fill_ellipse_alpha(fb, tx + ox, ty - 3 + oy, 4, 5 + flick.max(0), b_info.mote_color, 250);
            fill_circle(fb, tx + ox, ty - 2 + oy, 2, 0xFFF7B8);
            put_px(fb, tx + ox, ty - 2 + oy, 0xFFFFFF);
        }

        // Drifting warm embers
        for m in 0..14u32 {
            let mx = ((m * 41 + room.biome * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 18 - (((self.world.tick + m * 23) % 234) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 5.0) as i32;
            fill_circle_alpha(fb, mx + drift, my, 1, b_info.mote_color, 120);
            put_px(fb, mx + drift, my, 0xFFF7E0);
        }

        // 3. Textured masonry tiles
        let down_open = !self.room_boss_locked();
        draw_room_tiles(fb, room, b_info, cam_xi, cam_yi, sx_off, sy_off, down_open, self.world.tick);

        // 4. Doors
        let boss_lock = self.room_boss_locked();
        if room.door_l { self.draw_world_door(fb, room, DoorSide::Left, self.door_dest_kind(-1, 0), !boss_lock, cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_r { self.draw_world_door(fb, room, DoorSide::Right, self.door_dest_kind(1, 0), !boss_lock, cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_u { self.draw_world_door(fb, room, DoorSide::Up, self.door_dest_kind(0, -1), !boss_lock, cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_d { self.draw_world_door(fb, room, DoorSide::Down, self.door_dest_kind(0, 1), !boss_lock, cam_xi, cam_yi, sx_off, sy_off); }

        // 5. Save Shrine, Rune Tablets, Merchant
        if let Some((shx, shy)) = room.shrine {
            draw_save_shrine(fb, shx as i32 + ox, shy as i32 + oy, self.world.tick);
            if (self.world.px - shx).abs() < 40.0 && (self.world.py - shy).abs() < 46.0 && self.world.dialogue.is_none() {
                draw_text_shadow(fb, shx as i32 - 42 + ox, shy as i32 - 54 + oy, "UP: SAVE & REST", 0xB8FFCA, 1);
            }
        }
        for tab in &room.tablets {
            let near = (self.world.px - tab.x).abs() < 30.0 && (self.world.py - tab.y).abs() < 40.0 && self.world.dialogue.is_none();
            draw_rune_tablet(fb, tab.x as i32 + ox, tab.y as i32 + oy, near, self.world.tick);
        }
        if let Some((mx, my)) = room.merchant {
            draw_merchant(fb, mx as i32 + ox, my as i32 + oy, self.world.tick);
            if (self.world.px - mx).abs() < 28.0 && (self.world.py - my).abs() < 42.0 && self.world.dialogue.is_none() {
                draw_text_shadow(fb, mx as i32 - 24 + ox, my as i32 - 66 + oy, "UP: TALK", 0xFFE27A, 1);
            }
        }

        // 6. Diegetic opening prompts in THE VESTIBULE (vanish once performed!)
        if room.id == 0 && self.world.dialogue.is_none() {
            if (self.world.seen_flags & (1 << 4)) == 0 {
                draw_text_shadow(fb, 40 + ox, 198 + oy, "ARROWS: MOVE", 0x9DEFFF, 1);
            }
            if (self.world.seen_flags & (1 << 5)) == 0 && self.world.px > 180.0 {
                draw_text_shadow(fb, 256 + ox, 162 + oy, "HOLD X: AIM · RELEASE!", 0xFFE27A, 1);
            }
        }
        if room.id == 2 && !self.world.spikes_unlocked && self.world.dialogue.is_none() {
            draw_text_shadow(fb, 204 + ox, 54 + oy, "NEED SPIKES", 0x7CF3FF, 1);
        }

        // 7. Crystal Bumpers & Cracked Crystal Walls
        for b in &room.bumpers {
            draw_bumper(fb, b.x as i32 + ox, b.y as i32 + oy, b.r as i32, b.hit_flash, self.world.tick);
        }
        for c in &room.crystals {
            if !c.broken {
                draw_crystal_wall(fb, c.x as i32 + ox, c.y as i32 + oy, c.w as i32, c.h as i32, c.req_combo, c.shake, self.world.tick);
            }
        }

        // 8. Urns & Pedestals
        for u in &room.urns {
            if !u.broken { draw_urn(fb, u.x as i32 + ox, u.y as i32 + oy); }
        }
        for p in &room.pedestals {
            if !p.taken {
                draw_pedestal(fb, p.x as i32 + ox, p.y as i32 + oy, p.kind, p.price, self.world.gold, self.world.tick);
                if (self.world.px - p.x).abs() < 30.0 && (self.world.py - p.y).abs() < 46.0 && self.world.dialogue.is_none() {
                    let (label, lcol) = match p.kind {
                        PedestalKind::Relic(it) => (it.name(), it.color()),
                        PedestalKind::SoulOrb => ("SOUL SHIELD", 0x5CEBFF),
                        _ => ("HEART", 0xFF5A8A),
                    };
                    draw_text_shadow(fb, p.x as i32 - label.len() as i32 * 3 + ox, p.y as i32 - 58 + oy, label, lcol, 1);
                    let pr = if p.price > 0 { if self.world.gold >= p.price { "UP: BUY" } else { "NEED GOLD" } } else { "UP: TAKE" };
                    draw_text_shadow(fb, p.x as i32 - pr.len() as i32 * 3 + ox, p.y as i32 - 68 + oy, pr, 0xFFF2A6, 1);
                }
            }
        }

        // 9. Afterimages & Pickups
        for &(ax, ay, life, col) in &self.world.afterimages {
            fill_rect_alpha(fb, ax as i32 - 9 + ox, ay as i32 - 22 + oy, 18, 20, col, life as u32 * 18);
        }
        for pk in &self.world.pickups {
            let x = pk.x as i32 + ox;
            let y = pk.y as i32 - 5 + oy;
            radial_glow(fb, x, y, 8, 0xFFD23F, 44);
            draw_coin_icon(fb, x, y, self.world.tick);
        }

        // 10. Enemies
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            match e.kind {
                EnemyKind::HardHat => draw_hardhat(fb, ex, ey, e.shielded, e.chill > 0, e.telegraph, self.world.tick),
                EnemyKind::Gargoyle => draw_gargoyle(fb, ex, ey, self.world.px >= e.x, e.chill > 0, e.telegraph),
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, e.chill > 0, self.world.tick),
                EnemyKind::HopSlime => draw_slime(fb, ex, ey, e.vy, e.chill > 0, e.telegraph),
                EnemyKind::IronSentinel => draw_iron_sentinel(fb, ex, ey, e.chill > 0, e.hurt_flash > 0, e.telegraph || e.stagger > 0, self.world.tick),
                _ => {}
            }
            if e.kind != EnemyKind::IronSentinel && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                fill_rect(fb, ex - 8, ey - 24, bw, 3, INK);
                fill_rect(fb, ex - 7, ey - 23, (fw - 2).max(1), 1, 0xFF5A5A);
            }
        }

        // 11. Round glowing projectiles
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

        // 12. Bullet-time midnight dim overlay while aiming (makes Cube, ray & targets POP!)
        if self.world.aiming && self.world.mode == Mode::Playing {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06081A, 128);
            // Re-draw interactive bounce targets above dim layer so bank shots read clearly!
            for b in &room.bumpers {
                draw_bumper(fb, b.x as i32 + ox, b.y as i32 + oy, b.r as i32, b.hit_flash, self.world.tick);
            }
            let (pts, bounce_pt) = self.simulate_aim_preview();
            for (i, &(px, py, post)) in pts.iter().enumerate() {
                let col = if post { 0xFFD23F } else { 0x9DEFFF };
                let r = if i % 2 == 0 { 2 } else { 1 };
                fill_circle_alpha(fb, px as i32 + ox, py as i32 + oy, r, col, if post { 245 } else { 220 });
            }
            if let Some((bx, by)) = bounce_pt {
                let marker_c = if self.world.spikes_out { 0xB8F8FF } else { 0xFFD23F };
                draw_ring(fb, bx as i32 + ox, by as i32 + oy, 7, 1, marker_c, 240);
                if self.world.spikes_out {
                    draw_line(fb, bx as i32 - 3 + ox, by as i32 - 3 + oy, bx as i32 + 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                    draw_line(fb, bx as i32 + 3 + ox, by as i32 - 3 + oy, bx as i32 - 3 + ox, by as i32 + 3 + oy, 1, 0xFFFFFF);
                }
            }
        }

        // 13. THE CUBE! (with directional spikes pointing along clinging wall or travel/aim vector!)
        if self.world.mode != Mode::Dead {
            let (sp_dx, sp_dy) = if self.world.clinging_wall == -1 {
                (-1.0, 0.0)
            } else if self.world.clinging_wall == 1 {
                (1.0, 0.0)
            } else if self.world.clinging_wall == 2 {
                (0.0, -1.0)
            } else if self.world.aiming {
                (self.world.aim_dx, self.world.aim_dy)
            } else if self.world.vx.abs() > 0.5 || self.world.vy.abs() > 0.5 {
                let len = self.world.vx.hypot(self.world.vy).max(0.01);
                (self.world.vx / len, self.world.vy / len)
            } else {
                (if self.world.facing_right { 1.0 } else { -1.0 }, 0.0)
            };
            draw_the_cube(
                fb,
                self.world.px as i32 + ox,
                self.world.py as i32 + oy,
                self.world.facing_right,
                self.world.on_ground,
                self.world.slide_timer > 0 || self.world.aiming,
                self.world.spikes_out,
                sp_dx,
                sp_dy,
                self.world.bounce_combo,
                self.world.hurt_timer > 0 && (self.world.tick & 2) == 0,
                self.world.squash,
                if self.world.aiming { 8 } else { self.world.shade_glint },
                self.world.tick,
            );
            // Tiny sleek slide-energy bar right beneath The Cube while sliding!
            if self.world.slide_timer > 0 {
                let w = ((self.world.slide_timer as i32 * 22) / 26).clamp(1, 22);
                fill_rect(fb, self.world.px as i32 - 11 + ox, self.world.py as i32 + 3 + oy, 22, 2, 0x101321);
                fill_rect(fb, self.world.px as i32 - 11 + ox, self.world.py as i32 + 3 + oy, w, 2, if self.world.bounce_combo >= 2 { 0xFFD23F } else { 0x7CF3FF });
            }
        }

        // 13. Particles, shockwaves & damage pops
        for pt in &self.world.particles {
            let x = pt.x as i32 + ox;
            let y = pt.y as i32 + oy;
            if pt.size >= 3 { fill_circle_alpha(fb, x, y, pt.size / 2, pt.color, 220); } else { fill_rect(fb, x, y, pt.size, pt.size, pt.color); }
        }
        for &(swx, swy, life, col) in &self.world.shockwaves {
            let r = (24 - life as i32).max(4) + 2;
            draw_ring(fb, swx as i32 + ox, swy as i32 + oy, r, 2, col, (life as u32 * 18).min(210));
        }
        for d in &self.world.dmg_pops {
            draw_text_shadow(fb, d.x as i32 - d.text.len() as i32 * 3 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }

        draw_vignette(fb);
    }

    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 26;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_text_shadow(fb, (SCREEN_W as i32 - name.len() as i32 * 6) / 2, y0 - 11, name, 0xFFF2C2, 1);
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

        if matches!(self.world.mode, Mode::Title | Mode::ConfirmOverwrite) {
            let mut t_fb = vec![0u32; SCREEN_W * SCREEN_H];
            self.render_title_screen(&mut t_fb);
            if self.world.fade_alpha > 0 {
                fill_rect_alpha(&mut t_fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fade_alpha as u32);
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

        // Minimalist corner HUD (ice-blue HP gems, cyan Soul Shields, gold, Prism badge, Combo!)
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
        if self.world.spikes_unlocked {
            let scol = if self.world.spikes_out { 0xFFFFFF } else { 0x678099 };
            draw_text_shadow(fb, 52, 23, if self.world.spikes_out { "SPIKES:ON" } else { "SPIKES:OFF" }, scol, 1);
        }
        if self.world.bounce_combo >= 2 {
            let ccol = if self.world.bounce_combo >= 4 { 0xFFFFFF } else { 0xFFD23F };
            draw_text_shadow(fb, 14, 38, &format!("{}x COMBO", self.world.bounce_combo), ccol, 1);
        }

        // Minimal top-right Mini-map (6-room Opening Act!)
        let mm_x = SCREEN_W as i32 - 58;
        let mm_y = 14;
        fill_rect_alpha(fb, mm_x - 4, mm_y - 8, 54, 30, 0x07040E, 165);
        stroke_rect(fb, mm_x - 4, mm_y - 8, 54, 30, 0x4A4169);
        for (ri, r) in self.world.rooms.iter().enumerate() {
            if !r.visited { continue; }
            let rx = mm_x + r.gx * 9;
            let ry = mm_y + (r.gy + 1) * 8 - 4;
            let col = if ri == self.world.cur_room {
                0xFFFFFF
            } else if r.kind == RoomKind::Boss {
                0xFF5A5A
            } else if r.shrine.is_some() {
                0x57E37A
            } else if r.kind == RoomKind::Treasure {
                0xFFE26A
            } else {
                0x7CF3FF
            };
            fill_rect(fb, rx, ry, 7, 5, col);
        }

        // Bottom Boss HP bar (after dramatic drop-in completes!)
        if self.world.boss_drop_timer == 0 && self.world.dialogue.is_none() && self.world.mode == Mode::Playing {
            let room = &self.world.rooms[self.world.cur_room];
            if let Some(boss) = self.world.enemies.iter().find(|e| e.alive && e.kind == EnemyKind::IronSentinel) {
                Self::draw_boss_bar_bottom(fb, room.boss_name, boss.hp, boss.max_hp);
            }
        }

        if self.world.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            draw_text_shadow(fb, 240 - r.name.len() as i32 * 3, 18, r.name, floor_biome(r.biome).mote_color, 1);
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.banner {
            fill_rect_alpha(fb, 108, 52, 264, 30, 0x090512, 204);
            fill_rect(fb, 124, 52, 232, 1, col);
            fill_rect(fb, 124, 81, 232, 1, col);
            draw_text_shadow(fb, 240 - t1.len() as i32 * 3, 57, t1, col, 1);
            draw_text_shadow(fb, 240 - t2.len() as i32 * 3, 69, t2, 0xECFCFF, 1);
        }
        if let Some((biome_id, frames_left)) = self.world.biome_card {
            let elapsed = 165u16.saturating_sub(frames_left);
            let alpha = if elapsed < 24 { (elapsed as u32 * 220) / 24 } else if frames_left < 36 { (frames_left as u32 * 220) / 36 } else { 220 };
            let b = floor_biome(biome_id);
            let cy = 88;
            fill_rect_alpha(fb, 24, cy - 26, SCREEN_W as i32 - 48, 54, 0x06040C, (alpha * 5) / 10);
            let line_w = ((alpha * 256) / 220) as i32;
            fill_rect_alpha(fb, 240 - line_w / 2, cy - 18, line_w, 1, 0x7CF3FF, alpha);
            fill_rect_alpha(fb, 240 - line_w / 2, cy + 20, line_w, 1, 0x7CF3FF, alpha);
            if alpha > 75 {
                draw_text_shadow(fb, 240 - b.name.len() as i32 * 6, cy - 10, b.name, 0xE6FCFF, 2);
                draw_text_shadow(fb, 240 - b.sub.len() as i32 * 3, cy + 8, b.sub, 0x7CF3FF, 1);
            }
        }

        // Rising-inflection Dialogue Box with mini Cube portrait!
        if let Some(ref dlg) = self.world.dialogue {
            let by = SCREEN_H as i32 - 58;
            fill_rect_alpha(fb, 34, by, 412, 46, 0x07050E, 232);
            fill_rect(fb, 54, by, 372, 1, 0x7CF3FF);
            fill_rect(fb, 54, by + 45, 372, 1, 0x7CF3FF);
            let rising = dlg.current_text().contains('?');
            if dlg.speaker == Speaker::Cube {
                draw_cube_portrait(fb, 44, by + 9, rising);
            }
            let shown: String = dlg.current_text().chars().take(dlg.char_idx).collect();
            let speaker_lbl = match dlg.speaker {
                Speaker::Cube => "THE CUBE",
                Speaker::Merchant => "MERCHANT",
                Speaker::Tablet => "RUNE TABLET",
            };
            draw_text_shadow(fb, 80, by + 8, speaker_lbl, 0x7CF3FF, 1);
            draw_text_shadow(fb, 80, by + 22, &shown, 0xFFF7E0, 1);
            if dlg.is_page_done() && (self.world.tick / 14) % 2 == 0 {
                draw_text_shadow(fb, 392, by + 32, "Z/OK >", 0xFFD23F, 1);
            }
        }

        match self.world.mode {
            Mode::Dead => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08030B, 175);
                fill_rect(fb, 118, 94, 244, 1, 0x7CF3FF);
                fill_rect(fb, 118, 168, 244, 1, 0x7CF3FF);
                draw_text_shadow(fb, 148, 106, "MELTED?", 0x9DEFFF, 2);
                draw_text_shadow(fb, 134, 132, &format!("MAX COMBO {}x  |  DEATHS {}", self.world.max_combo, self.world.deaths), 0xFFE26A, 1);
                draw_text_shadow(fb, 128, 152, "ENTER/Z: RESPAWN AT SHRINE", 0x7CF3FF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08040E, 195);
                fill_rect(fb, 94, 72, 292, 2, 0x7CF3FF);
                fill_rect(fb, 94, 184, 292, 2, 0x7CF3FF);
                draw_text_shadow(fb, 138, 86, "ACT 1 CLEAR?", 0x9DEFFF, 2);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 118, 118, &format!("TIME {}:{:02}  ·  MAX COMBO {}x  ·  {}%", secs / 60, secs % 60, self.world.max_combo, self.meta.completion_pct(self.world.rooms.len())), 0xFFF2A6, 1);
                draw_text_shadow(fb, 148, 136, "PRETTY COOL? I GUESS?", 0x7CF3FF, 1);
                draw_text_shadow(fb, 108, 162, "ENTER/Z: KEEP ROAMING  |  UP: NEW GAME", 0xECFCFF, 1);
            }
            _ => {}
        }

        if self.world.fade_alpha > 0 {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030A, self.world.fade_alpha as u32);
        }
    }

    fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 224);
        stroke_rect(fb, 24, 18, 432, 234, 0x7CF3FF);
        draw_text_shadow(fb, 38, 28, "WORLD MAP", 0x9DEFFF, 2);
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(fb, 260, 30, &format!("{}%   TIME {}:{:02}", self.meta.completion_pct(self.world.rooms.len()), secs / 60, secs % 60), 0xFFE26A, 1);

        let (ox, oy, sx, sy) = (130, 126, 48, 34);
        for (i, r) in self.world.rooms.iter().enumerate() {
            let rx = ox + r.gx * sx;
            let ry = oy + r.gy * sy;
            if !r.visited {
                stroke_rect(fb, rx, ry, 34, 22, 0x262038);
                continue;
            }
            if r.door_r { fill_rect(fb, rx + 34, ry + 8, 14, 5, 0x7A7296); }
            if r.door_d { fill_rect(fb, rx + 14, ry + 22, 5, 12, 0x7A7296); }
            let col = match r.kind {
                RoomKind::Boss => 0x7A2136,
                RoomKind::Treasure => 0x6E5A20,
                _ => 0x2D506E,
            };
            fill_rect(fb, rx, ry, 34, 22, col);
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 { 0xFFFFFF } else { 0x7CF3FF };
            stroke_rect(fb, rx, ry, 34, 22, border);
            if r.shrine.is_some() { draw_text(fb, rx + 14, ry + 7, "S", 0xB8FFCA, 1); }
            else if r.kind == RoomKind::Boss { draw_text(fb, rx + 14, ry + 7, "B", 0xFFF2A6, 1); }
            else if r.kind == RoomKind::Treasure { draw_text(fb, rx + 14, ry + 7, "P", 0xFFD23F, 1); }
        }
        // Legend!
        draw_text_shadow(fb, 40, 198, "S: SHRINE   B: BOSS   P: PRISM CROWN", 0xB8C6DB, 1);
        let cur = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 40, 214, &format!("LOCATION: {}", cur.name), 0x7CF3FF, 1);
        draw_text_shadow(fb, 40, 232, "X/START: MENU   TAB/SEL: CLOSE", 0x9C94B8, 1);
    }

    fn render_title_screen(&self, fb: &mut [u32]) {
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 165 {
                (8 + t / 8, 9 + t / 12, 26 + t / 8)
            } else {
                let h = t - 165;
                (30 + h / 3, 18 + h / 5, 40 - (h / 5).min(20))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
        for s in 0..54u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 142) as i32 + 4;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            put_px(fb, sx, sy, if blink { 0xE6FCFF } else if s % 3 == 0 { 0x7CF3FF } else { 0x5E5485 });
        }
        let (mx, my) = (328, 86);
        radial_glow(fb, mx, my, 84, 0x5CEBFF, 36);
        radial_glow(fb, mx, my, 52, 0xB8F8FF, 52);
        fill_circle(fb, mx, my, 30, 0xE6FCFF);
        fill_circle(fb, mx - 8, my - 6, 6, 0xBFE8F5);
        fill_circle(fb, mx + 10, my + 7, 5, 0xB2DFEE);

        for x in 0..SCREEN_W as i32 {
            let ridge = 188 + ((x as f32 * 0.018).sin() * 14.0) as i32 + ((x as f32 * 0.045).cos() * 6.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x161229);
        }
        for &(tx, th, w) in &[(266, 76, 20), (378, 134, 24), (426, 98, 28)] {
            fill_rect(fb, tx, 228 - th, w, th, 0x120D20);
            fill_rect(fb, tx + 2, 228 - th, 3, th, 0x261E40);
            draw_line(fb, tx + w / 2, 228 - th - 26, tx - 2, 228 - th, 2, 0x120D20);
            draw_line(fb, tx + w / 2, 228 - th - 26, tx + w + 2, 228 - th, 2, 0x120D20);
            fill_ellipse_alpha(fb, tx + w / 2, 228 - th - 6, w / 2, 14, 0x120D20, 256);
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xD9531A };
            fill_rect(fb, tx + w / 2 - 2, 228 - th + 16, 4, 12, wcol);
            radial_glow(fb, tx + w / 2, 228 - th + 22, 16, 0xFF9F43, 38);
            if th > 88 { fill_rect(fb, tx + w / 2 - 2, 228 - th + 42, 4, 10, wcol); }
        }
        for row in 0..32i32 {
            let t = row as f32 / 32.0;
            fill_rect_alpha(fb, 0, 192 + row, SCREEN_W as i32, 1, 0x3A2E5E, (t * t * 58.0) as u32);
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

        // Heroic glossy cyan THE CUBE overlooking the gothic Citadel!
        draw_the_cube(fb, 353, 224, false, true, false, false, -1.0, 0.0, 0, false, 0.0, if (self.world.tick / 35) % 4 == 0 { 8 } else { 0 }, self.world.tick);

        radial_glow(fb, 104, 62, 74, 0x5CEBFF, 28);
        draw_text_shadow(fb, 38, 36, "THE", 0x9DEFFF, 4);
        draw_text_shadow(fb, 38, 68, "CUBE", 0xFFFFFF, 4);
        fill_rect(fb, 38, 102, 168, 2, 0x7CF3FF);
        fill_circle(fb, 208, 103, 2, 0xFFFFFF);
        draw_text_shadow(fb, 38, 110, "SUBZERO CITADEL?", 0xB8C6DB, 1);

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
            draw_text_shadow(fb, 56, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
        }
        if self.meta.has_save {
            let st = format!("SAVE {}%  ·  MAX COMBO?", self.meta.completion_pct(self.world.rooms.len()));
            draw_text_shadow(fb, 38, 244, &st, 0x7CF3FF, 1);
        } else {
            draw_text_shadow(fb, 38, 244, "UP/DOWN: SELECT   ENTER/Z: START", 0x9C94B8, 1);
        }

        if self.world.show_controls {
            fill_rect_alpha(fb, 46, 74, 388, 140, 0x07040E, 242);
            fill_rect(fb, 66, 74, 348, 1, 0x7CF3FF);
            fill_rect(fb, 66, 213, 348, 1, 0x7CF3FF);
            draw_text_shadow(fb, 198, 88, "CONTROLS", 0x7CF3FF, 2);
            draw_text_shadow(fb, 76, 118, "MOVE / AIM       : ARROWS / WASD / D-PAD", 0xECFCFF, 1);
            draw_text_shadow(fb, 76, 134, "JUMP             : Z / SPACE / CROSS", 0xECFCFF, 1);
            draw_text_shadow(fb, 76, 150, "AIM / LAUNCH     : HOLD X/SHIFT -> RELEASE!", 0x9DEFFF, 1);
            draw_text_shadow(fb, 76, 166, "FROST SPIKES     : HOLD C / R-CLICK / L1", 0xFFD23F, 1);
            draw_text_shadow(fb, 76, 182, "INTERACT / READ  : UP  |  ENTER: PAUSE", 0x57E37A, 1);
            draw_text_shadow(fb, 168, 198, "PRESS ANY KEY TO CLOSE", 0x9C94B8, 1);
        }

        if self.world.mode == Mode::ConfirmOverwrite {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 175);
            fill_rect_alpha(fb, 128, 92, 224, 84, 0x0B0814, 240);
            fill_rect(fb, 142, 92, 196, 1, 0xFF7B7B);
            fill_rect(fb, 142, 175, 196, 1, 0xFF7B7B);
            draw_text_shadow(fb, 162, 106, "OVERWRITE SAVE?", 0xFFD23F, 1);
            for (i, lbl) in ["YES, RESET", "NO, KEEP IT"].iter().enumerate() {
                let sel = i as u8 == self.world.overwrite_cursor;
                let y = 128 + i as i32 * 18;
                if sel { fill_circle(fb, 176, y + 3, 2, 0x7CF3FF); }
                draw_text_shadow(fb, 186, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
            }
        }
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 204);
        fill_rect(fb, 148, 46, 184, 1, 0x7CF3FF);
        fill_rect(fb, 148, 220, 184, 1, 0x7CF3FF);
        draw_text_shadow(fb, 196, 56, "PAUSED", 0x9DEFFF, 2);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 240 - room.name.len() as i32 * 3, 76, room.name, 0x7CF3FF, 1);
        let music_lbl = if self.audio.music_enabled { "MUSIC: ON" } else { "MUSIC: OFF" };
        let items = ["RESUME", "WORLD MAP", "STATS", music_lbl, "RESPAWN AT SHRINE", "TITLE SCREEN"];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 98 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 150, y - 3, 180, 13, 0x7CF3FF, 52);
                fill_circle(fb, 158, y + 3, 2, 0xFFFFFF);
            }
            draw_text_shadow(fb, 168, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
        }
        draw_text_shadow(fb, 146, 206, "X: BACK  SEL/TAB: MAP  Z: OK", 0x9C94B8, 1);
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 228);
        fill_rect(fb, 36, 20, 408, 1, 0x7CF3FF);
        fill_rect(fb, 36, 250, 408, 1, 0x7CF3FF);
        draw_text_shadow(fb, 42, 28, "CUBE STATS", 0x9DEFFF, 2);
        let secs = self.world.run_ticks / 60;
        draw_text_shadow(fb, 42, 58, &format!("HP {}/{}   MAX COMBO {}x   GOLD {}   TIME {}:{:02}", self.world.hp, self.world.stats.max_hp, self.world.max_combo, self.world.gold, secs / 60, secs % 60), 0xFFE26A, 1);
        draw_text_shadow(fb, 42, 80, if self.world.spikes_unlocked { "ABILITY: FROST SPIKES (GRAB WALLS & +2 DMG!)" } else { "ABILITY: AIM & RICOCHET (DEFEAT BOSS 1!)" }, 0x7CF3FF, 1);
        for (i, &it) in self.world.items.iter().take(6).enumerate() {
            let y = 108 + i as i32 * 18;
            draw_item_icon(fb, 42, y - 1, it);
            draw_text_shadow(fb, 58, y, it.name(), it.color(), 1);
            draw_text_shadow(fb, 198, y, it.desc(), 0xC8D4E8, 1);
        }
        draw_text_shadow(fb, 148, 234, "X/ENTER: BACK   SEL/TAB: MAP", 0x9C94B8, 1);
    }
}
