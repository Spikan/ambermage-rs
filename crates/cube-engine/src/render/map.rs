//! Full-screen LDtk-driven World Map overlay.

use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    stroke_rect, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{draw_line, fill_circle};
use crate::rooms::{RoomKind, TILE};
use crate::world::{DoorSide, WorldRoom};

impl CubeGame {
    /// LDtk-driven World Map with pulsing amber Unexplored Exit markers!
    pub(super) fn render_pause_map(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x07050E, 232);
        crate::gfx::draw_bevel_panel(fb, 18, 12, 444, 246, 0x0A0714, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 118, 22, "THE ASHEN BELFRY", 0x9DEFFF, 1, 2);
        let secs = self.world.run_ticks / 60;
        let visited_cnt = self.world.rooms.iter().filter(|r| r.visited).count();
        draw_text_shadow(
            fb,
            246,
            22,
            &format!("{}/{} rooms   {}%   {}:{:02}", visited_cnt, self.world.rooms.len(), self.live_completion_pct(), secs / 60, secs % 60),
            0xFFE26A,
            1,
        );

        // Fit the entire LDtk world layout (`world_x`, `world_y`, `w*16`, `h*16`) cleanly into the map viewport!
        let (vp_x, vp_y, vp_w, vp_h) = (26.0f32, 42.0f32, 428.0f32, 154.0f32);
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;
        for r in &self.world.rooms {
            min_x = min_x.min(r.world_x);
            min_y = min_y.min(r.world_y);
            max_x = max_x.max(r.world_x + r.w as i32 * TILE);
            max_y = max_y.max(r.world_y + r.h as i32 * TILE);
        }
        let span_w = (max_x - min_x).max(1) as f32;
        let span_h = (max_y - min_y).max(1) as f32;
        let scale = (vp_w / span_w).min(vp_h / span_h);
        let off_x = vp_x + (vp_w - span_w * scale) * 0.5;
        let off_y = vp_y + (vp_h - span_h * scale) * 0.5;

        let map_rect = |r: &WorldRoom| -> (i32, i32, i32, i32) {
            let x0 = (off_x + (r.world_x - min_x) as f32 * scale).round() as i32;
            let y0 = (off_y + (r.world_y - min_y) as f32 * scale).round() as i32;
            let x1 = (off_x + (r.world_x + r.w as i32 * TILE - min_x) as f32 * scale).round() as i32;
            let y1 = (off_y + (r.world_y + r.h as i32 * TILE - min_y) as f32 * scale).round() as i32;
            (x0, y0, (x1 - x0).max(8), (y1 - y0).max(6))
        };
        let door_anchor = |r: &WorldRoom, d: &crate::world::DoorLink| -> (i32, i32) {
            let (wx, wy) = match d.side {
                DoorSide::Left => (r.world_x as f32, r.world_y as f32 + (d.pos as f32 + 2.5) * TILE as f32),
                DoorSide::Right => ((r.world_x + r.w as i32 * TILE) as f32, r.world_y as f32 + (d.pos as f32 + 2.5) * TILE as f32),
                DoorSide::Up => (r.world_x as f32 + (d.pos as f32 + 2.0) * TILE as f32, r.world_y as f32),
                DoorSide::Down => (r.world_x as f32 + (d.pos as f32 + 2.0) * TILE as f32, (r.world_y + r.h as i32 * TILE) as f32),
            };
            (
                (off_x + (wx - min_x as f32) * scale).round() as i32,
                (off_y + (wy - min_y as f32) * scale).round() as i32,
            )
        };
        let pulse_amber = if (self.world.tick / 15) % 2 == 0 { 0xFFE27A } else { 0xFF8838 };

        // 1. Draw DoorLink connectors directly between real door anchor positions!
        for r in &self.world.rooms {
            if !r.visited {
                continue;
            }
            for d in &r.doors {
                let nbr = &self.world.rooms[d.target_room];
                let g_closed = self.is_door_link_closed(d);
                let unvis = !nbr.visited;
                let col = if g_closed { 0xD94E4E } else if unvis { pulse_amber } else { 0x7A7296 };
                let (ax, ay) = door_anchor(r, d);
                if let Some(bd) = nbr.doors.iter().find(|bd| bd.target_room == r.id && bd.side == d.side.opposite()) {
                    let (bx, by) = door_anchor(nbr, bd);
                    if unvis || r.id < nbr.id {
                        draw_line(fb, ax, ay, bx, by, 2, col);
                    }
                } else {
                    let (dx, dy) = d.side.dir();
                    draw_line(fb, ax, ay, ax + dx * 6, ay + dy * 6, 2, col);
                }
            }
        }

        // 2. Faint preview boxes for unvisited rooms touching a visited room
        for r in &self.world.rooms {
            if r.visited {
                continue;
            }
            if r.doors.iter().any(|d| self.world.rooms[d.target_room].visited) {
                let (rx, ry, rw, rh) = map_rect(r);
                fill_rect_alpha(fb, rx, ry, rw, rh, 0x262038, 120);
                stroke_rect(fb, rx, ry, rw, rh, if r.shrine.is_some() { 0x62E8FF } else { 0x5E5238 });
                if r.shrine.is_some() {
                    let pulse_c = if (self.world.tick / 12) % 2 == 0 { 0xE8FCFF } else { 0x62E8FF };
                    fill_circle(fb, rx + rw / 2, ry + rh / 2, 3, pulse_c);
                } else {
                    draw_text_centered(fb, rx + rw / 2, ry + rh / 2 - 4, "?", pulse_amber, 1);
                }
            }
        }

        // 3. Draw visited rooms at their true LDtk proportions with solid-tile silhouettes!
        let mut hovered_name: Option<&str> = None;
        for (i, r) in self.world.rooms.iter().enumerate() {
            if !r.visited {
                continue;
            }
            let (rx, ry, rw, rh) = map_rect(r);
            if self.world.input.mouse_visible
                && self.world.input.mouse_x >= rx as f32
                && self.world.input.mouse_x <= (rx + rw) as f32
                && self.world.input.mouse_y >= ry as f32
                && self.world.input.mouse_y <= (ry + rh) as f32
            {
                hovered_name = Some(r.name);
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
            fill_rect(fb, rx, ry, rw, rh, col);

            // Subtle internal solid-tile silhouette so shafts, ledges, and runways read instantly!
            for py in 1..(rh - 1) {
                let ty = (((py as f32 / rh as f32) * r.h as f32) as usize).min(r.h.saturating_sub(1));
                for px in 1..(rw - 1) {
                    let tx = (((px as f32 / rw as f32) * r.w as f32) as usize).min(r.w.saturating_sub(1));
                    if r.tiles[ty * r.w + tx] == crate::rooms::RoomTile::Solid {
                        put_px(fb, rx + px, ry + py, 0x161224);
                    }
                }
            }

            let biome_border = match r.biome {
                1 => 0x8FD8FF,
                2 => 0x9C8EE8,
                3 => 0x6F9BB8,
                4 => 0xE86F68,
                _ => 0xFFE27A,
            };
            let border = if i == self.world.cur_room && (self.world.tick / 10) % 2 == 0 {
                0xFFFFFF
            } else {
                biome_border
            };
            stroke_rect(fb, rx, ry, rw, rh, border);

            let cy = ry + rh / 2 - 4;
            if r.shrine.is_some() {
                draw_text_centered(fb, rx + rw / 2, cy, "S", 0xB8FFCA, 1);
                if r.ashton.is_some() {
                    fill_rect(fb, rx + rw - 6, ry + 2, 4, 4, 0xFF8C9E);
                }
            } else if r.merchant.is_some() {
                draw_text_centered(fb, rx + rw / 2, cy, "M", 0xFFE27A, 1);
            } else if r.ashton.is_some() {
                draw_text_centered(fb, rx + rw / 2, cy, "A", 0xFF8C9E, 1);
            } else if r.kind == RoomKind::Boss {
                draw_text_centered(fb, rx + rw / 2, cy, "B", 0xFF9E9E, 1);
            } else if r.kind == RoomKind::Treasure {
                draw_text_centered(fb, rx + rw / 2, cy, "R", 0xFFD23F, 1);
            }

            // Exact live player position dot inside current room!
            if i == self.world.cur_room {
                let px_dot = rx + ((self.world.player.px / (r.w as f32 * TILE as f32)) * rw as f32)
                    .clamp(2.0, (rw - 3) as f32) as i32;
                let py_dot = ry + (((self.world.player.py - 12.0) / (r.h as f32 * TILE as f32)) * rh as f32)
                    .clamp(2.0, (rh - 3) as f32) as i32;
                fill_rect(fb, px_dot - 1, py_dot - 1, 3, 3, 0x7CF3FF);
                put_px(fb, px_dot, py_dot, 0xFFFFFF);
            }
        }

        draw_text_centered(fb, 240, 206, "Amber ?: Unvisited exit   Red: Locked gate", pulse_amber, 1);
        draw_text_centered(fb, 240, 220, "S Font  M Shop  A Ashton  B Boss  R Relic", 0x9CA6BF, 1);
        let cur_lbl = hovered_name.unwrap_or(self.world.rooms[self.world.cur_room].name);
        draw_text_centered(fb, 240, 236, cur_lbl, 0xE6FCFF, 1);
    }

}
