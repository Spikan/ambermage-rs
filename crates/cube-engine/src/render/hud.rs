//! Gameplay HUD (HP/armor/gold, LDtk corner radar, boss bar, banners, dialogue box,
//! Dead/Won overlays, and pixel-art mouse cursor).

use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    text_width, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::fill_circle;
use crate::rooms::{floor_biome, EnemyKind, RoomKind, TILE};
use crate::sprites::{draw_ashton_portrait, draw_cube_portrait};
use crate::types::{InputDevice, Mode, Speaker};
use crate::world::DoorSide;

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
    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 26;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_gothic_header(fb, 240, y0 - 13, name, 0xFFF2C2, 1, 2);
        crate::gfx::draw_bevel_panel(fb, x0 - 4, y0 - 3, bw + 8, 12, 0x100816, 0x05030B, 0xFFE26A, 0x7A4F22);
        fill_rect(fb, x0 - 1, y0, bw + 2, 6, 0x07040C);
        if fill_w > 0 {
            fill_rect(fb, x0, y0, fill_w, 6, if hp <= max_hp / 2 { 0xFF3E4D } else { 0xC93845 });
            fill_rect(fb, x0, y0, fill_w, 2, 0xFFF2C2);
            fill_rect(fb, x0, y0 + 5, fill_w, 1, 0x6E1B28);
        }
        fill_circle(fb, x0 - 5, y0 + 3, 3, 0xFFE26A);
        fill_circle(fb, x0 + bw + 5, y0 + 3, 3, 0xFFE26A);
    }


    pub(super) fn render_gameplay_hud(&self, fb: &mut [u32]) {
        let live_pct = self.live_completion_pct();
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

        let secs = self.world.run_ticks / 60;
        draw_text_shadow(
            fb,
            10,
            22,
            &format!("{:02}:{:02}", secs / 60, secs % 60),
            0xFFD23F,
            1,
        );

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
        crate::gfx::draw_bevel_panel(fb, mm_x0, mm_y0, mm_w, mm_h, 0x090612, 0x05030B, 0x6A6094, 0x2A2342);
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
            crate::gfx::draw_bevel_panel(fb, 96, 50, 288, 30, 0x0B0816, 0x05030B, col, 0x3D3554);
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
            let (hi_c, lo_c) = match cur_sp {
                Speaker::Ashton => (0xFF8C9E, 0x6E2738),
                Speaker::Tablet if is_stele => (0xC8B8E8, 0x4A4066),
                _ => (0x7CF3FF, 0x2A4F7A),
            };
            crate::gfx::draw_bevel_panel(fb, 28, by, 424, 48, 0x0B0816, 0x05030B, hi_c, lo_c);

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
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 212);
                crate::gfx::draw_bevel_panel(fb, 86, 46, 308, 174, 0x0C0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
                draw_gothic_header(fb, 240, 62, "ACT I COMPLETE", 0x9DEFFF, 2, 4);
                let secs = self.world.run_ticks / 60;
                draw_text_centered(
                    fb,
                    240,
                    92,
                    &format!("Time  {:02}:{:02}     Explored  {}%", secs / 60, secs % 60, live_pct),
                    0xFFF2A6,
                    1,
                );
                draw_text_centered(
                    fb,
                    240,
                    112,
                    &format!(
                        "Relics  {}/{}     Deaths  {}",
                        self.world.progress.items.len(),
                        crate::save::ACT1_RELIC_COUNT,
                        self.world.progress.deaths
                    ),
                    0xECFCFF,
                    1,
                );
                draw_text_centered(
                    fb,
                    240,
                    132,
                    &format!("Yellow Circles  {}", self.world.progress.gold),
                    0xFFD23F,
                    1,
                );
                draw_text_centered(
                    fb,
                    240,
                    158,
                    "The Cube survived Ashton's kiln, uh yeah.",
                    0x7CF3FF,
                    1,
                );
                let msg = format!("{}  Keep Exploring    {}  New Run", dev.confirm_pair(), dev.up());
                draw_text_centered(fb, 240, 188, &msg, 0xC8C0DE, 1);
            }
            _ => {}
        }

    }

    /// Crisp pixel-art mouse cursor: icy pointer in menus, notched cyan reticle in gameplay.
    pub(super) fn draw_mouse_cursor(&self, fb: &mut [u32]) {
        Self::draw_mouse_cursor_raw(
            fb,
            self.world.input.input_device,
            self.world.input.mouse_visible,
            self.world.input.mouse_x,
            self.world.input.mouse_y,
            self.world.mode == Mode::Playing,
        );
    }

    pub(super) fn draw_mouse_cursor_raw(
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
