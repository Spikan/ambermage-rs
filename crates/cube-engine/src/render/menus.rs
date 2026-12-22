//! Title screen, dash tutorial card, controls overlay, pause menu, and stats view.

use crate::art::draw_biome_backdrop;
use crate::font::{
    draw_gothic_header, draw_text_centered, draw_text_shadow, fill_rect, fill_rect_alpha, put_px,
    stroke_rect, SCREEN_H, SCREEN_W,
};
use crate::game::CubeGame;
use crate::gfx::{
    apply_vignette_lut, draw_filigree_divider, draw_ring, fill_circle, fill_circle_alpha,
    fill_ellipse_alpha, fill_triangle, radial_glow,
};
use crate::items::draw_item_icon;
use crate::rooms::{floor_biome, RoomKind};
use crate::sprites::{draw_ash_husk, draw_ashton, draw_tarnished_bell, draw_the_cube};
use crate::types::{InputDevice, Mode, SpikeFace};

impl CubeGame {
    /// Short 9-second live-rendered 3-beat animated dash tutorial shown on New Game!
    pub(super) fn render_dash_tutorial(&self, fb: &mut [u32]) {
        let t = self.world.menu.tutorial_tick as i32;
        let phase = (t / 180).clamp(0, 2);
        let f = t % 180; // frame within current 3-second beat

        // Twilight Belfry backdrop
        let b = floor_biome(2);
        draw_biome_backdrop(fb, 0, b, RoomKind::Start, self.world.tick, 0.0, 0.0, 0, 0);
        // Clean solid stone demo floor (y = 200..270)
        fill_rect(fb, 0, 200, SCREEN_W as i32, 70, 0x15121F);
        fill_rect(fb, 0, 200, SCREEN_W as i32, 3, b.stone_hi);
        fill_rect(fb, 0, 200, SCREEN_W as i32, 1, 0xA8C0E0);

        let dev = self.world.input.input_device;
        // Clean top header + step label (no heavy filigree clutter)
        let (title, hint, key_lbl, key_active) = match phase {
            0 => (
                "ICE TACKLE",
                dev.tutorial_tap_hint(),
                dev.tutorial_tap_chip(),
                (38..54).contains(&f),
            ),
            1 => (
                "AIMED LAUNCH",
                dev.tutorial_hold_hint(),
                dev.tutorial_hold_chip(),
                (26..92).contains(&f),
            ),
            _ => (
                "ICE-SKATE",
                dev.tutorial_skate_hint(),
                dev.tutorial_skate_chip(),
                (18..28).contains(&f) || (34..48).contains(&f),
            ),
        };

        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, 54, 0x090711, 200);
        draw_text_centered(fb, 240, 12, title, 0xE6FCFF, 2);
        draw_text_centered(fb, 240, 34, hint, 0x9CB4CC, 1);

        // Animated miniature keycap chip (top-left of stage)
        let kx = 36;
        let ky = 68;
        let kw = 58;
        fill_rect(fb, kx, ky + if key_active { 1 } else { 0 }, kw, 18, if key_active { 0x3A6E8C } else { 0x1D1A2B });
        stroke_rect(fb, kx, ky + if key_active { 1 } else { 0 }, kw, 18, if key_active { 0x9DEFFF } else { 0x4E4769 });
        draw_text_centered(fb, kx + kw / 2, ky + 5 + if key_active { 1 } else { 0 }, key_lbl, if key_active { 0xFFFFFF } else { 0x9C94B8 }, 1);

        match phase {
            0 => {
                // Beat 1: Quick-Tap Ice Tackle smashing an Ash Husk!
                let (cx, sliding, husk_alive) = if f < 40 {
                    (130, false, true)
                } else if f < 78 {
                    let p = (f - 40) as f32 / 38.0;
                    (130 + (p * 170.0) as i32, true, p < 0.72)
                } else {
                    (300, false, false)
                };
                if husk_alive {
                    draw_ash_husk(fb, 260, 200, false, false, self.world.tick);
                } else if (68..96).contains(&f) {
                    let r = (f - 68) / 2 + 4;
                    draw_ring(fb, 260, 192, r, 2, 0x9DEFFF, 220 - ((f - 68) as u32 * 7));
                    draw_text_centered(fb, 260, 174 - (f - 68) / 3, "1", 0x9DEFFF, 1);
                }
                draw_the_cube(fb, cx, 200, true, true, false, sliding, false, false, SpikeFace::Right, false, if sliding { -0.22 } else { 0.0 }, if sliding { 8 } else { 0 }, self.world.tick);
            }
            1 => {
                // Beat 2: Hold to Bullet-Time Aim -> launch off ground -> ring Tarnished Bell!
                fill_rect(fb, 316, 138, 128, 7, 0x161224);
                fill_rect(fb, 318, 139, 124, 3, b.plat_top);
                let bell_flash = if (112..132).contains(&f) { 10 } else { 0 };
                draw_tarnished_bell(fb, 268, 108, 12, bell_flash, self.world.tick);

                if (26..92).contains(&f) {
                    fill_rect_alpha(fb, 0, 54, SCREEN_W as i32, 146, 0x06081A, 125);
                    draw_tarnished_bell(fb, 268, 108, 12, 0, self.world.tick);
                    // Sweeping dotted aim arc up toward the bell
                    for i in 1..=9i32 {
                        let u = i as f32 / 9.0;
                        let px = 128.0 + u * 136.0;
                        let py = 186.0 - u * 78.0 - (1.0 - (2.0 * u - 1.0).powi(2)) * 12.0;
                        fill_circle_alpha(fb, px as i32, py as i32, 2, 0x9DEFFF, 225);
                    }
                    draw_ring(fb, 268, 108, 16, 1, 0xFFD23F, 220);
                    draw_the_cube(fb, 128, 200, true, true, false, true, true, false, SpikeFace::Right, false, -0.25, 8, self.world.tick);
                } else if f < 26 {
                    draw_the_cube(fb, 128, 200, true, true, false, false, false, false, SpikeFace::Right, false, 0.0, 0, self.world.tick);
                } else if f < 118 {
                    let u = ((f - 92) as f32 / 26.0).clamp(0.0, 1.0);
                    let cx = 128 + (u * 138.0) as i32;
                    let cy = 200 - (u * 90.0) as i32;
                    draw_the_cube(fb, cx, cy, true, false, false, true, true, false, SpikeFace::Right, false, -0.2, 6, self.world.tick);
                } else {
                    let u = ((f - 118) as f32 / 34.0).clamp(0.0, 1.0);
                    let cx = 266 + (u * 102.0) as i32;
                    let cy = 110 + (u * 28.0) as i32;
                    draw_the_cube(fb, cx, cy, true, u >= 0.99, false, u < 0.7, true, false, SpikeFace::Right, false, 0.0, 0, self.world.tick);
                }
            }
            _ => {
                // Beat 3: Hold-to-Slick glide across a gap preserving momentum!
                fill_rect(fb, 200, 200, 96, 10, 0x0A0812);
                for sx in (206..290).step_by(8) {
                    fill_triangle(fb, sx, 209, sx + 6, 209, sx + 3, 200, 0x8F9BB3);
                }
                let (cx, cy, skating, on_g) = if f < 36 {
                    (92, 200, false, true)
                } else if f < 74 {
                    let p = (f - 36) as f32 / 38.0;
                    (92 + (p * 102.0) as i32, 200, true, true)
                } else if f < 130 {
                    let p = (f - 74) as f32 / 56.0;
                    let arc = (p * std::f32::consts::PI).sin() * 48.0;
                    (194 + (p * 156.0) as i32, 200 - arc as i32, true, false)
                } else {
                    (350 + ((f - 130).min(30)), 200, f < 156, true)
                };
                draw_the_cube(fb, cx, cy, true, on_g, skating, false, false, false, SpikeFace::Right, false, if !on_g { 0.14 } else { 0.0 }, 0, self.world.tick);
            }
        }

        // Bottom 3-dot progress bar + understated start prompt
        for i in 0..3 {
            let active = i == phase;
            fill_rect(fb, 214 + i * 20, 232, 12, 3, if active { 0x7CF3FF } else { 0x35314A });
        }
        draw_text_centered(fb, 240, 246, self.world.input.input_device.tutorial_begin_prompt(), 0x9C94B8, 1);
        apply_vignette_lut(fb, &self.vignette_lut, 0x05030B);
    }

    pub(super) fn render_title_screen(&self, fb: &mut [u32]) {
        // Bold 16-bit twilight sky with ordered checkerboard dither seams (Sonic Mania vibe!)
        crate::gfx::draw_banded_dither_sky(
            fb,
            &[0x090C1E, 0x10142D, 0x1A1B3F, 0x26214D, 0x382854, 0x4E3254],
            12,
        );
        for s in 0..54u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 142) as i32 + 4;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            put_px(fb, sx, sy, if blink { 0xE6FCFF } else if s % 3 == 0 { 0x7CF3FF } else { 0x5E5485 });
        }
        let (mx, my) = (332, 84);
        radial_glow(fb, mx, my, 84, 0x5CEBFF, 36);
        radial_glow(fb, mx, my, 52, 0xB8F8FF, 52);
        fill_circle(fb, mx, my, 29, 0xE6FCFF);
        fill_circle(fb, mx - 8, my - 6, 6, 0xBFE8F5);
        fill_circle(fb, mx + 10, my + 7, 5, 0xB2DFEE);

        // Two-layer twilight mountain range behind the distant Belfry keep
        for x in 0..SCREEN_W as i32 {
            let xf = x as f32;
            let far_r = 166 + ((xf * 0.013 + 0.8).sin() * 18.0) as i32 + ((xf * 0.031).cos() * 7.0) as i32;
            fill_rect(fb, x, far_r, 1, SCREEN_H as i32 - far_r, 0x1D1936);
            let ridge = 190 + ((xf * 0.019).sin() * 13.0) as i32 + ((xf * 0.045).cos() * 5.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x141024);
        }
        // Distant curtain wall & crenellations tying the castle towers together
        fill_rect(fb, 276, 178, 168, 50, 0x120D20);
        for bx in (278..442).step_by(10) {
            fill_rect(fb, bx, 173, 5, 5, 0x120D20);
        }
        for &(tx, th, w) in &[(266, 80, 20), (378, 138, 24), (426, 100, 28)] {
            fill_rect(fb, tx, 228 - th, w, th, 0x100B1C);
            fill_triangle(fb, tx - 3, 228 - th, tx + w + 3, 228 - th, tx + w / 2, 228 - th - 28, 0x100B1C);
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xD9531A };
            fill_rect(fb, tx + w / 2 - 2, 228 - th + 16, 4, 12, wcol);
            radial_glow(fb, tx + w / 2, 228 - th + 22, 16, 0xFF9F43, 38);
        }
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x110B1A);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 3, 0x5C4D7D);
        // Subtle drifting ground mist along causeway rim
        for m in 0..4i32 {
            let mxx = ((m * 130 + (self.world.tick as i32 / 5)) % (SCREEN_W as i32 + 100)) - 50;
            fill_ellipse_alpha(fb, mxx, 223, 58, 7, 0x4A5C88, 36);
        }
        for &fx in &[294, 412] {
            let fl = ((self.world.tick as f32 * 0.3 + fx as f32).sin() * 2.0) as i32;
            radial_glow(fb, fx, 206, 42 + fl * 2, 0xFF8838, 66);
            fill_rect(fb, fx - 6, 214, 12, 10, 0x2D233D);
            fill_ellipse_alpha(fb, fx, 209, 5, 6 + fl.max(0), 0xFF7B29, 250);
            fill_circle(fb, fx, 210, 3, 0xFFF7B8);
            fill_rect_alpha(fb, fx - 14, 224, 28, 2, 0xFF9F43, 110);
        }

        draw_the_cube(fb, 336, 224, true, true, false, false, false, false, SpikeFace::Right, false, 0.0, if (self.world.tick / 35) % 4 == 0 { 8 } else { 0 }, self.world.tick);
        draw_ashton(fb, 382, 224, false, self.world.tick);

        radial_glow(fb, 112, 62, 74, 0x5CEBFF, 28);
        draw_gothic_header(fb, 114, 34, "THE", 0x0A1024, 2, 6);
        draw_gothic_header(fb, 112, 32, "THE", 0x9DEFFF, 2, 6);
        draw_gothic_header(fb, 115, 61, "CUBE", 0x09142B, 4, 6);
        draw_gothic_header(fb, 112, 59, "CUBE", 0x5CEBFF, 4, 6);
        draw_gothic_header(fb, 112, 57, "CUBE", 0xFFFFFF, 4, 6);
        draw_filigree_divider(fb, 112, 98, 84, 0x7CF3FF);
        draw_text_centered(fb, 112, 108, "Act I: The Ashen Belfry", 0xE8C89B, 1);

        let labels: &[&str] = if self.meta.has_save {
            &["Continue", "New Game", "Controls", "Exit"]
        } else {
            &["Begin Journey", "Controls", "Exit"]
        };
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.menu.title_cursor;
            let y = 142 + i as i32 * 18;
            if sel {
                crate::gfx::draw_bevel_panel(
                    fb,
                    42,
                    y - 3,
                    140,
                    14,
                    0x172A46,
                    0x07040C,
                    0x7CF3FF,
                    0x2A4F7A,
                );
                fill_circle(fb, 51, y + 4, 2, 0xFFFFFF);
            }
            draw_text_centered(fb, 112, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
        }
        let dev = self.world.input.input_device;
        if self.meta.has_save {
            draw_text_centered(fb, 112, 244, &format!("Sanctuary Save · {}%", self.meta.completion_pct(self.world.rooms.len())), 0x7CF3FF, 1);
        } else {
            let msg = format!("{}: Select   {}: Begin", dev.nav_vertical(), dev.confirm_pair());
            draw_text_centered(fb, 112, 244, &msg, 0x9C94B8, 1);
        }

        if self.world.menu.show_controls {
            self.draw_controls_overlay(fb);
        }

        if self.world.mode == Mode::ConfirmOverwrite {
            fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x05030B, 175);
            crate::gfx::draw_bevel_panel(fb, 128, 92, 224, 84, 0x0E0A19, 0x05030B, 0xFFD257, 0x5E4A59);
            draw_text_centered(fb, 240, 106, "Overwrite Sanctuary Save?", 0xFFD257, 1);
            for (i, lbl) in ["Yes, Begin Anew", "No, Keep Save"].iter().enumerate() {
                let sel = i as u8 == self.world.menu.overwrite_cursor;
                let y = 128 + i as i32 * 18;
                if sel {
                    crate::gfx::draw_bevel_panel(fb, 158, y - 3, 164, 14, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
                }
                draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0x9C94B8 }, 1);
            }
        }
        apply_vignette_lut(fb, &self.vignette_lut, 0x05030B);
    }

    fn draw_controls_overlay(&self, fb: &mut [u32]) {
        let dev = self.world.input.input_device;
        crate::gfx::draw_bevel_panel(fb, 34, 58, 412, 156, 0x0A0816, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 72, "CONTROLS", 0x9DEFFF, 2, 3);
        let (move_s, jump_s, tackle_s, launch_s, spike_s, meta_s) = match dev {
            InputDevice::KeyboardMouse => (
                "Move / Slope Dive        Arrows (Hold Down)",
                "Jump / Long-Jump         Z / Space",
                "Dash / Tackle (1 dmg)    Tap X / L-Click",
                "Aimed Launch (2 dmg)     Hold X / L-Click (aim)",
                "Frost Spikes (1 side)    Hold C / R-Click",
                "Menus: Wheel / L-Click / R-Click   Map: Tab",
            ),
            InputDevice::Xbox => (
                "Move / Slope Dive        D-Pad / Stick (Down)",
                "Jump / Long-Jump         A",
                "Dash / Tackle (1 dmg)    Tap B / RB / RT",
                "Aimed Launch (2 dmg)     Hold B / RB / RT",
                "Frost Spikes (1 side)    Hold Y / LB / LT",
                "Interact: D-Up  Map: View   Pause: Menu",
            ),
            InputDevice::PlayStation => (
                "Move / Slope Dive        D-Pad / Stick (Down)",
                "Jump / Long-Jump         X",
                "Dash / Tackle (1 dmg)    Tap Circle / R1 / R2",
                "Aimed Launch (2 dmg)     Hold Circle / R1 / R2",
                "Frost Spikes (1 side)    Hold Triangle / L1 / L2",
                "Interact: D-Up  Map: Share  Pause: Options",
            ),
            InputDevice::Touch => (
                "Move / Slope Dive        D-Pad (Hold Down)",
                "Jump / Long-Jump         Jump Button",
                "Dash / Tackle (1 dmg)    Quick Swipe on Screen",
                "Aimed Launch (2 dmg)     Drag & Release on Screen",
                "Frost Spikes (1 side)    Hold Spikes Button",
                "Interact: Up    Map: Map    Pause: Menu",
            ),
        };
        draw_text_shadow(fb, 58, 102, move_s, 0xECFCFF, 1);
        draw_text_shadow(fb, 58, 118, jump_s, 0xECFCFF, 1);
        draw_text_shadow(fb, 58, 134, tackle_s, 0x9DEFFF, 1);
        draw_text_shadow(fb, 58, 150, launch_s, 0x7CF3FF, 1);
        draw_text_shadow(fb, 58, 166, spike_s, 0xFFD23F, 1);
        draw_text_shadow(fb, 58, 182, meta_s, 0x9C94B8, 1);
    }

    pub(super) fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 208);
        if self.world.menu.show_controls {
            self.draw_controls_overlay(fb);
            let dev = self.world.input.input_device;
            let back_hint = if dev == InputDevice::KeyboardMouse {
                "Click / X / R-Click: Back".to_string()
            } else {
                format!("{}: Back", dev.back())
            };
            draw_text_centered(fb, 240, 224, &back_hint, 0x9C94B8, 1);
            return;
        }
        crate::gfx::draw_bevel_panel(fb, 134, 34, 212, 202, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 46, "PAUSED", 0x9DEFFF, 2, 3);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_centered(fb, 240, 68, room.name, 0x7CF3FF, 1);
        let music_lbl = if self.audio.music_enabled { "Music: On" } else { "Music: Off" };
        let items = [
            "Resume",
            "World Map",
            "Powers & Status",
            "Controls",
            music_lbl,
            "Return to Sanctuary",
            "Title Screen",
        ];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.menu.pause_cursor;
            let y = 88 + i as i32 * 17;
            if sel {
                crate::gfx::draw_bevel_panel(fb, 148, y - 3, 184, 14, 0x172A46, 0x07040C, 0x7CF3FF, 0x2A4F7A);
            }
            draw_text_centered(fb, 240, y, lbl, if sel { 0xFFFFFF } else { 0xB8C6DB }, 1);
        }
        let dev = self.world.input.input_device;
        let footer = if dev == InputDevice::KeyboardMouse {
            "X/R-Click Back  Tab Map  Z Select".to_string()
        } else {
            format!("{} Back   {} Map   {} Confirm", dev.back(), dev.map(), dev.confirm())
        };
        draw_text_centered(fb, 240, 216, &footer, 0x9C94B8, 1);
    }

    pub(super) fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 232);
        crate::gfx::draw_bevel_panel(fb, 34, 22, 412, 226, 0x0B0918, 0x05030B, 0x7CF3FF, 0x2A4F7A);
        draw_gothic_header(fb, 240, 32, "STATUS", 0x9DEFFF, 1, 3);
        let secs = self.world.run_ticks / 60;
        draw_text_centered(
            fb,
            240,
            54,
            &format!(
                "HP {}/{}   Armor {}   Gold {}   Gates {}/2   {}:{:02}",
                self.world.player.hp, self.world.progress.stats.max_hp, self.world.player.soul_hp, self.world.progress.gold, (self.world.progress.gates_open & 0b11).count_ones(), secs / 60, secs % 60
            ),
            0xFFE26A,
            1,
        );
        if self.world.progress.items.is_empty() {
            draw_text_centered(fb, 240, 124, "No Ice Cube Powers yet.", 0x8F88A8, 1);
        } else {
            for (i, &it) in self.world.progress.items.iter().take(8).enumerate() {
                let y = 76 + i as i32 * 18;
                draw_item_icon(fb, 48, y - 1, it);
                draw_text_shadow(fb, 66, y, it.name(), it.color(), 1);
                draw_text_shadow(fb, 206, y, it.desc(), 0xC8D4E8, 1);
            }
        }
        let dev = self.world.input.input_device;
        let footer = if dev == InputDevice::KeyboardMouse {
            "X/R-Click Back   Tab Map".to_string()
        } else {
            format!("{}/{} Back   {} Map", dev.back(), dev.pause(), dev.map())
        };
        draw_text_centered(fb, 240, 232, &footer, 0x9C94B8, 1);
    }
}
