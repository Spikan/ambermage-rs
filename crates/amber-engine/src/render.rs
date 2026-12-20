//! Moody atmospheric rendering layer for Amber Mage:
//! - True sweeping crescent Staff Slash arc + swinging staff crystal!
//! - Radial additive lighting on torches, shrines, merchant lantern, projectiles & player
//! - Circular shockwave rings, lightning glow lines, soft round motes, door emblems
//! - Sleek minimalist corner HUD, Castlevania/Hollow Knight bottom Boss HP bar
//! - Cinematic twilight Title Screen with circular cratered moon & floating menu.

use crate::art::{draw_biome_backdrop, draw_room_tiles, draw_vignette};
use crate::font::{
    draw_text, draw_text_shadow, fill_rect, fill_rect_alpha, put_px, stroke_rect, SCREEN_H,
    SCREEN_W,
};
use crate::gfx::{
    draw_crescent_slash, draw_glow_line, draw_line, draw_ring, fill_circle, fill_circle_alpha,
    fill_ellipse_alpha, radial_glow,
};
use crate::game::AmberGame;
use crate::items::{draw_coin_icon, draw_item_icon};
use crate::rooms::{floor_biome, EnemyKind, PedestalKind, RoomKind, TILE};
use crate::sprites::{
    draw_amber_mage, draw_door_emblem, draw_gargoyle, draw_hardhat, draw_iron_sentinel,
    draw_merchant, draw_pedestal, draw_pyro_archon, draw_save_shrine, draw_slime,
    draw_solar_sovereign, draw_urn, draw_wisp,
};
use crate::types::{Mode, SlashDir};
use crate::world::{DoorSide, GateKind, WorldRoom};

pub const TRANS_FRAMES: u8 = 12;
const INK: u32 = 0x120A18;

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
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, ox + 18, y - 10, dest_kind, glow_c);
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
                fill_rect(fb, x - 4, oy, 72, 28, INK);
                fill_rect(fb, x - 2, oy, 68, 26, frame_c);
                if open {
                    radial_glow(fb, x + 32, oy + 14, 26, accent_c, 32);
                    fill_rect(fb, x + 2, oy, 60, 22, 0x07040C);
                    fill_rect(fb, x - 2, oy + 22, 68, 2, accent_c);
                    draw_text_shadow(fb, x + 29, oy + 28, "^", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, oy + 16, 60, 6, accent_c);
                }
                if matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, x + 32, oy + 14, dest_kind, glow_c);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                // Recessed dark shaft opening with iron grate slats (no giant opaque brown slab!)
                fill_rect(fb, x - 2, y + 2, 68, 30, INK);
                fill_rect(fb, x + 2, y + 4, 60, 26, 0x07040C);
                for sx in (x + 10..x + 60).step_by(12) {
                    fill_rect(fb, sx, y + 5, 2, 24, 0x262038);
                }
                if open {
                    radial_glow(fb, x + 32, y + 4, 24, accent_c, 28);
                    fill_rect(fb, x + 2, y + 2, 60, 3, glow_c);
                    draw_text_shadow(fb, x + 29, y - 10, "v", glow_c, 1);
                } else {
                    fill_rect(fb, x + 2, y + 2, 60, 3, accent_c);
                }
                if open && matches!(dest_kind, RoomKind::Boss | RoomKind::Treasure) {
                    draw_door_emblem(fb, x + 32, y + 16, dest_kind, glow_c);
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
                radial_glow(fb, 9 + ox, y + 32, 28, col, 62);
                fill_rect(fb, 2 + ox, y, 14, 64, INK);
                fill_rect(fb, 4 + ox, y + 2, 10, 60, col);
                draw_text_shadow(fb, 18 + ox, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Right => {
                let x = room.w as i32 * TILE - 16 + ox;
                let y = room.door_r_row as i32 * TILE + oy;
                radial_glow(fb, x + 7, y + 32, 28, col, 62);
                fill_rect(fb, x, y, 14, 64, INK);
                fill_rect(fb, x + 2, y + 2, 10, 60, col);
                draw_text_shadow(fb, x - 40, y + 26, kind.label(), bright, 1);
            }
            DoorSide::Up => {
                let x = room.door_u_col as i32 * TILE + ox;
                radial_glow(fb, x + 32, 25 + oy, 34, col, 60);
                fill_rect(fb, x, 18 + oy, 64, 14, INK);
                fill_rect(fb, x + 2, 20 + oy, 60, 10, col);
                if kind == GateKind::ThreeSeals {
                    for s in 0..3u8 {
                        let lit = (self.world.seals & (1u8 << s)) != 0;
                        fill_circle(fb, x + 14 + s as i32 * 18, 40 + oy, 5, INK);
                        fill_circle(fb, x + 14 + s as i32 * 18, 40 + oy, 4, if lit { 0xFFD23F } else { 0x2D2440 });
                        if lit {
                            put_px(fb, x + 13 + s as i32 * 18, 39 + oy, 0xFFFFFF);
                        }
                    }
                    draw_text_shadow(fb, x + 11, 50 + oy, "3 SEALS", bright, 1);
                } else {
                    draw_text_shadow(fb, x + 14, 36 + oy, kind.label(), bright, 1);
                }
            }
            DoorSide::Down => {
                let x = room.door_d_col as i32 * TILE + ox;
                let y = (room.h as i32 - 2) * TILE + oy;
                radial_glow(fb, x + 32, y + 3, 28, col, 48);
                fill_rect(fb, x + 2, y, 60, 6, INK);
                fill_rect(fb, x + 4, y + 1, 56, 4, col);
                draw_text_shadow(fb, x + 17, y + 12, kind.label(), bright, 1);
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

        // 1. Horizontal + vertical parallax biome backdrop with volumetric god-rays!
        draw_biome_backdrop(fb, b_info, room.kind, self.world.tick, self.world.cam_x, self.world.cam_y, sx_off, sy_off);

        // 2. Atmospheric wall torches with true stepped radial pools & teardrop flame!
        for &(tx, ty) in &room.torches {
            let flick = ((self.world.tick as f32 * 0.35 + tx as f32).sin() * 2.0) as i32;
            let rad = 42 + flick * 2;
            radial_glow(fb, tx + ox, ty - 4 + oy, rad, b_info.mote_color, 58 + (flick.max(0) as u32 * 8));
            // Wrought-iron sconce bracket
            fill_rect(fb, tx - 3 + ox, ty + 1 + oy, 6, 3, INK);
            fill_rect(fb, tx - 2 + ox, ty + 3 + oy, 4, 8, 0x3D2A24);
            // Teardrop layered flame
            fill_ellipse_alpha(fb, tx + ox, ty - 3 + oy, 4, 5 + flick.max(0), b_info.mote_color, 250);
            fill_circle(fb, tx + ox, ty - 2 + oy, 2, 0xFFF7B8);
            put_px(fb, tx + ox, ty - 2 + oy, 0xFFFFFF);
        }

        // Soft drifting atmospheric embers / spores
        for m in 0..14u32 {
            let mx = ((m * 41 + room.biome * 19) % (SCREEN_W as u32 - 32)) as i32 + 16;
            let my = SCREEN_H as i32 - 18 - (((self.world.tick + m * 23) % 234) as i32);
            let drift = ((self.world.tick as f32 * 0.04 + m as f32).sin() * 5.0) as i32;
            fill_circle_alpha(fb, mx + drift, my, 1, b_info.mote_color, 130);
            put_px(fb, mx + drift, my, 0xFFF7E0);
        }

        // 3. Textured auto-tiled masonry
        let down_open = !self.room_boss_locked() && self.side_locked_gate(DoorSide::Down).is_none();
        draw_room_tiles(fb, room, b_info, cam_xi, cam_yi, sx_off, sy_off, down_open, self.world.tick);

        // 4. Doors (with restored Boss skull / Treasure crown landmarks!) & gates
        let boss_lock = self.room_boss_locked();
        if room.door_l { self.draw_world_door(fb, room, DoorSide::Left, self.door_dest_kind(-1, 0), !boss_lock && self.side_locked_gate(DoorSide::Left).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_r { self.draw_world_door(fb, room, DoorSide::Right, self.door_dest_kind(1, 0), !boss_lock && self.side_locked_gate(DoorSide::Right).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_u { self.draw_world_door(fb, room, DoorSide::Up, self.door_dest_kind(0, -1), !boss_lock && self.side_locked_gate(DoorSide::Up).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if room.door_d { self.draw_world_door(fb, room, DoorSide::Down, self.door_dest_kind(0, 1), !boss_lock && self.side_locked_gate(DoorSide::Down).is_none(), cam_xi, cam_yi, sx_off, sy_off); }
        if boss_lock {
            draw_text_shadow(fb, 206 + sx_off, 44 + sy_off, "BOSS SEALED", if (self.world.tick / 12) % 2 == 0 { 0xFF6B6B } else { 0xFFE26A }, 1);
        }
        for g in &room.gates {
            if !self.is_gate_unlocked(g.kind, g.flag_id) {
                self.draw_gate_overlay(fb, room, g.side, g.kind, cam_xi, cam_yi, sx_off, sy_off);
            }
        }

        // 5. Ornate emerald Save Shrine
        if let Some((shx, shy)) = room.shrine {
            draw_save_shrine(fb, shx as i32 + ox, shy as i32 + oy, self.world.tick);
            if (self.world.px - shx).abs() < 42.0 && (self.world.py - shy).abs() < 46.0 {
                draw_text_shadow(fb, shx as i32 - 45 + ox, shy as i32 - 54 + oy, "UP: SAVE & REST", 0xB8FFCA, 1);
            }
        }

        // 6. Travelling Merchant pilgrim stall & glowing brass lantern
        if let Some((mx, my)) = room.merchant {
            draw_merchant(fb, mx as i32 + ox, my as i32 + oy, self.world.tick);
        }

        // 7. Amphora Urns & Glowing Pedestals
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

        // 8. Soft dash afterimages & glowing pickups
        for &(ax, ay, _fr, life) in &self.world.afterimages {
            fill_ellipse_alpha(fb, ax as i32 + ox, ay as i32 - 14 + oy, 8, 13, 0xFF9E3B, life as u32 * 16);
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
                    radial_glow(fb, x, y, 9, 0xFF5A8A, 50);
                    fill_circle(fb, x, y, 4, INK);
                    fill_circle(fb, x, y, 3, 0xFF5A8A);
                    put_px(fb, x - 1, y - 1, 0xFFFFFF);
                }
            }
        }

        // 9. Enemies (clean atmospheric silhouettes — NO wireframe elite boxes!)
        for e in &self.world.enemies {
            if !e.alive { continue; }
            let ex = e.x as i32 + ox;
            let ey = e.y as i32 + oy;
            if e.is_elite {
                radial_glow(fb, ex, ey - 10, 20, if (self.world.tick / 8) % 2 == 0 { 0xFFD23F } else { 0xFF4757 }, 52);
                fill_rect(fb, ex - 3, ey - 26, 6, 3, 0xFFD23F);
                put_px(fb, ex - 3, ey - 27, 0xFFF7B8);
                put_px(fb, ex, ey - 28, 0xFFF7B8);
                put_px(fb, ex + 2, ey - 27, 0xFFF7B8);
            }
            let ch = e.chill > 0 || self.world.chrono_slow > 0;
            match e.kind {
                EnemyKind::HardHat => draw_hardhat(fb, ex, ey, e.shielded, ch, e.telegraph, self.world.tick),
                EnemyKind::Gargoyle => {
                    if e.telegraph {
                        draw_glow_line(
                            fb,
                            ex,
                            ey - 13,
                            self.world.px as i32 + ox,
                            self.world.py as i32 - 12 + oy,
                            0xFFE27A,
                            0xFF4757,
                        );
                    }
                    draw_gargoyle(fb, ex, ey, self.world.px >= e.x, ch, e.telegraph);
                }
                EnemyKind::FlutterWisp => draw_wisp(fb, ex, ey, ch, self.world.tick),
                EnemyKind::HopSlime => draw_slime(fb, ex, ey, e.vy, ch, e.telegraph),
                EnemyKind::IronSentinel => {
                    draw_iron_sentinel(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                }
                EnemyKind::PyroArchon => {
                    draw_pyro_archon(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                }
                EnemyKind::SolarSovereign => {
                    draw_solar_sovereign(fb, ex, ey, ch, e.hurt_flash > 0, e.telegraph, self.world.tick);
                }
            }
            if !matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign) && e.hp < e.max_hp {
                let bw = 16;
                let fw = ((e.hp.max(0) * bw) / e.max_hp.max(1)).min(bw);
                fill_rect(fb, ex - 8, ey - 24, bw, 3, INK);
                fill_rect(fb, ex - 7, ey - 23, (fw - 2).max(1), 1, 0xFF5A5A);
            }
        }

        // 10. Glowing lightning arcs, damage pops & round luminous projectiles with trails!
        for a in &self.world.arcs {
            let mx = ((a.x0 + a.x1) * 0.5) as i32 + ((self.world.tick as i32 * 3) % 7) - 3;
            let my = ((a.y0 + a.y1) * 0.5) as i32 + ((self.world.tick as i32 * 5) % 7) - 3;
            draw_glow_line(fb, a.x0 as i32 + ox, a.y0 as i32 + oy, mx + ox, my + oy, 0xFFFFFF, 0x4CE3FF);
            draw_glow_line(fb, mx + ox, my + oy, a.x1 as i32 + ox, a.y1 as i32 + oy, 0xFFFFFF, 0x4CE3FF);
        }
        for d in &self.world.dmg_pops {
            draw_text_shadow(fb, d.x as i32 - d.text.len() as i32 * 3 + ox, d.y as i32 + oy, &d.text, d.color, 1);
        }
        for pr in &self.world.projectiles {
            let x = pr.x as i32 + ox;
            let y = pr.y as i32 + oy;
            let r = (pr.size / 2).max(2);
            // Motion trail spark behind bullet
            let tx = x - (pr.vx * 1.9) as i32;
            let ty = y - (pr.vy * 1.9) as i32;
            draw_line(fb, tx, ty, x, y, 1, pr.color);
            radial_glow(fb, x, y, r + 6, pr.color, if pr.friendly { 54 } else { 66 });
            fill_circle(fb, x, y, r + 1, INK);
            fill_circle(fb, x, y, r, pr.color);
            put_px(fb, x - 1, y - 1, 0xFFFFFF);
        }

        // 11. Bigger Amber Mage + TRUE curved crescent Staff Slash arc!
        if self.world.mode != Mode::Dead {
            let charge_lv = if self.world.charge_ticks >= 44 { 2 } else if self.world.charge_ticks >= 16 { 1 } else { 0 };
            let slash_info = self.world.slash.as_ref().map(|sl| {
                // slash timer counts 8 -> 1; normalize progress 0.0 -> 1.0
                let prog = (1.0 - (sl.timer as f32 / 8.0)).clamp(0.0, 1.0);
                (sl.dir, prog)
            });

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
                slash_info,
                self.world.tick,
            );

            if let Some((sdir, prog)) = slash_info {
                let (cx, cy, base_ang, sweep) = match sdir {
                    SlashDir::Right => (self.world.px as i32 + 6 + ox, self.world.py as i32 - 14 + oy, 0.0, 2.55),
                    SlashDir::Left => (self.world.px as i32 - 6 + ox, self.world.py as i32 - 14 + oy, std::f32::consts::PI, 2.55),
                    SlashDir::Up => (self.world.px as i32 + ox, self.world.py as i32 - 18 + oy, -std::f32::consts::FRAC_PI_2, 2.6),
                    SlashDir::Down => (self.world.px as i32 + ox, self.world.py as i32 - 6 + oy, std::f32::consts::FRAC_PI_2, 2.6),
                };
                let (outer_c, mid_c) = if self.world.stats.frost_level > 0 {
                    (0x38AFFF, 0x9DEFFF)
                } else if self.world.stats.chain_level > 0 {
                    (0xE6A840, 0xFFF2A6)
                } else {
                    (0xE86318, 0xFFC86B)
                };
                draw_crescent_slash(fb, cx, cy, 31.0, 6.2, base_ang, sweep, prog, outer_c, mid_c, 0xFFFFFF);
                // Crisp tip flash sparkle on the leading edge
                if prog < 0.75 {
                    let head_a = base_ang + sweep * 0.42 - prog * 0.25;
                    let sx = cx + (head_a.cos() * 31.0) as i32;
                    let sy = cy + (head_a.sin() * 31.0) as i32;
                    radial_glow(fb, sx, sy, 14, mid_c, 74);
                }
            }

            let n = self.world.stats.shield_orbs;
            let base_ang = self.world.tick as f32 * 0.09;
            for i in 0..n {
                let ang = base_ang + (i as f32 / n as f32) * std::f32::consts::TAU;
                let orx = (self.world.px + ang.cos() * 27.0) as i32 + ox;
                let ory = (self.world.py - 14.0 + ang.sin() * 27.0) as i32 + oy;
                radial_glow(fb, orx, ory, 10, 0x57E37A, 55);
                fill_circle(fb, orx, ory, 4, INK);
                fill_circle(fb, orx, ory, 3, 0x57E37A);
                put_px(fb, orx - 1, ory - 1, 0xE8FFE8);
            }
        }

        // Round dust puffs & ember sparks + true circular shockwave rings!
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
            draw_ring(fb, swx as i32 + ox, swy as i32 + oy, r, 2, col, (life as u32 * 18).min(210));
        }
        if self.world.muzzle_flash > 0 && self.world.mode != Mode::Dead {
            let dir = if self.world.facing_right { 1 } else { -1 };
            let mx = self.world.px as i32 + dir * 14 + ox;
            let my = self.world.py as i32 - 15 + oy;
            radial_glow(fb, mx, my, 12 + self.world.muzzle_flash as i32 * 3, 0xFFD23F, 120);
            fill_circle(fb, mx, my, 3, 0xFFFFFF);
        }

        draw_vignette(fb);
    }

    /// Ornate Castlevania / Hollow Knight bottom Boss HP bar with brass end-caps!
    fn draw_boss_bar_bottom(fb: &mut [u32], name: &str, hp: i32, max_hp: i32, rim: u32, fill: u32) {
        let bw = 260;
        let x0 = (SCREEN_W as i32 - bw) / 2;
        let y0 = SCREEN_H as i32 - 26;
        let fill_w = ((hp.max(0) * bw) / max_hp.max(1)).min(bw);
        draw_text_shadow(fb, (SCREEN_W as i32 - name.len() as i32 * 6) / 2, y0 - 11, name, 0xFFF2C2, 1);
        fill_rect_alpha(fb, x0 - 4, y0 - 3, bw + 8, 12, 0x07040C, 215);
        stroke_rect(fb, x0 - 2, y0 - 1, bw + 4, 8, rim);
        if fill_w > 0 {
            let bar_col = if hp <= max_hp / 2 { 0xFF3E4D } else { fill };
            fill_rect(fb, x0, y0, fill_w, 6, bar_col);
            fill_rect(fb, x0, y0, fill_w, 2, 0xFFF2C2);
        }
        // Ornate diamond end-caps
        fill_circle(fb, x0 - 5, y0 + 3, 3, rim);
        fill_circle(fb, x0 + bw + 5, y0 + 3, 3, rim);
        put_px(fb, x0 - 5, y0 + 2, 0xFFFFFF);
        put_px(fb, x0 + bw + 5, y0 + 2, 0xFFFFFF);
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

        // --- Minimalist floating Corner HUD (Hollow Knight / Dead Cells!) ---
        let fb = &mut self.fb;
        // HP amber gems (top-left, no chunky enclosing rectangle!)
        let mut hx = 14;
        for i in 0..self.world.stats.max_hp.min(12) {
            let filled = i < self.world.hp;
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, if filled { 0xE86318 } else { 0x241B30 });
            if filled {
                fill_circle(fb, hx - 1, 11, 2, 0xFFB042);
                put_px(fb, hx - 1, 10, 0xFFF7E0);
            }
            hx += 11;
        }
        // Cyan Soul Shield gems
        for _ in 0..self.world.soul_hp.min(4) {
            fill_circle(fb, hx, 12, 5, INK);
            fill_circle(fb, hx, 12, 4, 0x2CB6F2);
            put_px(fb, hx - 1, 10, 0xE8FCFF);
            hx += 11;
        }

        // Second tiny diegetic row: 3 liquid-filled Nova orbs + coin count + seal diamonds!
        let mut nx = 14;
        for k in 0..3u8 {
            let filled = k < self.world.spell_charges;
            fill_circle(fb, nx, 26, 5, INK);
            fill_circle(fb, nx, 26, 4, 0x1E172A);
            if filled {
                radial_glow(fb, nx, 26, 8, 0xFFD23F, 48);
                fill_circle(fb, nx, 26, 3, 0xFFD23F);
                put_px(fb, nx - 1, 24, 0xFFFFFF);
            } else if k == self.world.spell_charges && self.world.nova_soul > 0 {
                let r = ((self.world.nova_soul as i32 * 3) / 10).max(1);
                fill_circle(fb, nx, 26, r, 0xA8842C);
            }
            nx += 11;
        }
        draw_coin_icon(fb, nx + 6, 26, self.world.tick);
        draw_text_shadow(fb, nx + 14, 23, &format!("{}", self.world.gold), 0xFFD23F, 1);

        let sx0 = nx + 42;
        for s in 0..3u8 {
            let lit = (self.world.seals & (1u8 << s)) != 0;
            let gx = sx0 + s as i32 * 10;
            fill_circle(fb, gx, 26, 4, INK);
            fill_circle(fb, gx, 26, 3, if lit { 0xFFD23F } else { 0x261F36 });
            if lit { put_px(fb, gx - 1, 25, 0xFFFFFF); }
        }

        // Relic icons tucked cleanly below left corner
        for (idx, &it) in self.world.items.iter().take(12).enumerate() {
            draw_item_icon(fb, 10 + idx as i32 * 12, 36, it);
        }

        // Sleek minimal Mini-map top-right
        let mm_x = SCREEN_W as i32 - 64;
        let mm_y = 8;
        fill_rect_alpha(fb, mm_x - 4, mm_y - 3, 60, 40, 0x07040E, 165);
        stroke_rect(fb, mm_x - 4, mm_y - 3, 60, 40, 0x4A4169);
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
                0x6CE4FF
            };
            fill_rect(fb, rx, ry, 5, 4, col);
        }

        // Ornate bottom Boss HP bar during live boss battles!
        if self.world.boss_intro == 0 && self.world.mode == Mode::Playing {
            let room = &self.world.rooms[self.world.cur_room];
            if let Some(boss) = self.world.enemies.iter().find(|e| e.alive && matches!(e.kind, EnemyKind::IronSentinel | EnemyKind::PyroArchon | EnemyKind::SolarSovereign)) {
                let (rim, fill) = match boss.kind {
                    EnemyKind::IronSentinel => (0xFFE26A, 0xC93845),
                    EnemyKind::PyroArchon => (0xFFD23F, 0xE86318),
                    _ => (0xFFF2A6, 0xFFB042),
                };
                Self::draw_boss_bar_bottom(fb, room.boss_name, boss.hp, boss.max_hp, rim, fill);
            }
        }

        if self.world.room_toast > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            let lbl = r.name;
            draw_text_shadow(fb, 240 - lbl.len() as i32 * 3, 18, lbl, floor_biome(r.biome).mote_color, 1);
        }
        if let Some((ref t1, ref t2, col, _)) = self.world.banner {
            fill_rect_alpha(fb, 108, 52, 264, 30, 0x090512, 200);
            fill_rect(fb, 124, 52, 232, 1, col);
            fill_rect(fb, 124, 81, 232, 1, col);
            draw_text_shadow(fb, 240 - t1.len() as i32 * 3, 57, t1, col, 1);
            draw_text_shadow(fb, 240 - t2.len() as i32 * 3, 69, t2, 0xECFCFF, 1);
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
            let cy = 88;
            fill_rect_alpha(fb, 24, cy - 26, SCREEN_W as i32 - 48, 56, 0x06040C, (alpha * 6) / 10);
            let line_w = ((alpha * 256) / 220) as i32;
            let lx = 240 - line_w / 2;
            fill_rect_alpha(fb, lx, cy - 18, line_w, 1, b.mote_color, alpha);
            fill_rect_alpha(fb, lx, cy + 22, line_w, 1, b.mote_color, alpha);
            if line_w > 40 {
                fill_circle_alpha(fb, 240, cy - 18, 2, 0xFFF7B8, alpha);
                fill_circle_alpha(fb, 240, cy + 22, 2, 0xFFF7B8, alpha);
            }
            if alpha > 75 {
                draw_text_shadow(fb, 240 - b.name.len() as i32 * 6, cy - 10, b.name, 0xFFF7E0, 2);
                draw_text_shadow(fb, 240 - b.sub.len() as i32 * 3, cy + 10, b.sub, b.mote_color, 1);
            }
        }
        if self.world.boss_intro > 0 {
            let r = &self.world.rooms[self.world.cur_room];
            fill_rect_alpha(fb, 0, 72, SCREEN_W as i32, 122, 0x08040E, 224);
            fill_rect(fb, 0, 72, SCREEN_W as i32, 2, 0xFFD23F);
            fill_rect(fb, 0, 192, SCREEN_W as i32, 2, 0xFFD23F);
            radial_glow(fb, 112, 146, 54, 0xFFB042, 48);
            radial_glow(fb, 368, 142, 62, 0xFF4757, 52);
            draw_amber_mage(fb, 112, 168, true, true, false, false, true, false, 2, None, self.world.tick);
            draw_text_shadow(fb, 222, 122, "VS", 0xFFD23F, 3);
            match r.spawns.first().map(|s| s.kind) {
                Some(EnemyKind::SolarSovereign) => draw_solar_sovereign(fb, 368, 134, false, false, true, self.world.tick),
                Some(EnemyKind::PyroArchon) => draw_pyro_archon(fb, 368, 134, false, false, true, self.world.tick),
                _ => draw_iron_sentinel(fb, 368, 170, false, false, true, self.world.tick),
            }
            draw_text_shadow(fb, 78, 86, "AMBER MAGE", 0xFFB042, 1);
            draw_text_shadow(fb, 368 - (r.boss_name.len() as i32 * 3), 86, r.boss_name, 0xFFF2A6, 1);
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
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08030B, 175);
                fill_rect(fb, 118, 94, 244, 1, 0xFF5A5A);
                fill_rect(fb, 118, 168, 244, 1, 0xFF5A5A);
                draw_text_shadow(fb, 148, 106, "FALL OF MAGE", 0xFF7B7B, 2);
                draw_text_shadow(fb, 128, 132, &format!("SEALS {}/3  |  DEATHS {}  |  RELICS {}", self.world.seals_count(), self.world.deaths, self.world.items.len()), 0xFFE26A, 1);
                draw_text_shadow(fb, 120, 152, "ENTER/A: RESPAWN AT LAST SHRINE", 0x7CF3FF, 1);
            }
            Mode::Won => {
                fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x08040E, 195);
                fill_rect(fb, 94, 72, 292, 2, 0xFFD23F);
                fill_rect(fb, 94, 184, 292, 2, 0xFFD23F);
                draw_text_shadow(fb, 168, 86, "VICTORY!", 0xFFD23F, 3);
                let secs = self.world.run_ticks / 60;
                draw_text_shadow(fb, 126, 120, &format!("COMPLETION {}%  ·  TIME {}:{:02}", self.meta.completion_pct(self.world.rooms.len()), secs / 60, secs % 60), 0xFFF2A6, 1);
                draw_text_shadow(fb, 128, 136, &format!("RELICS {}  |  DEATHS {}  |  WINS {}", self.world.items.len(), self.world.deaths, self.meta.wins), 0x9EFFE2, 1);
                draw_text_shadow(fb, 108, 162, "ENTER/A: ROAM WORLD   |   UP: NEW GAME", 0x7CF3FF, 1);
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
                fill_circle(fb, rx + 12, ry + 8, 3, 0xFFE26A);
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

    /// Moody atmospheric Title Screen: cratered glowing moon, layered gothic spires,
    /// flickering braziers, mist, perched Amber Mage hero & clean floating typography!
    fn render_title_screen(&self, fb: &mut [u32]) {
        // 1. Deep twilight indigo-to-ember horizon gradient
        for y in 0..SCREEN_H {
            let t = y as u32;
            let (r, g, b) = if t < 165 {
                (9 + t / 7, 7 + t / 14, 24 + t / 9)
            } else {
                let h = t - 165;
                (34 + h / 2, 18 + h / 5, 38 - (h / 5).min(20))
            };
            fb[y * SCREEN_W..(y + 1) * SCREEN_W].fill((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }

        // Twinkling starfield
        for s in 0..54u32 {
            let sx = ((s * 97 + 23) % (SCREEN_W as u32 - 8)) as i32 + 4;
            let sy = ((s * 53 + 11) % 142) as i32 + 4;
            let blink = ((self.world.tick / 16 + s * 3) % 6) == 0;
            put_px(fb, sx, sy, if blink { 0xFFF7B8 } else if s % 3 == 0 { 0x9DEFFF } else { 0x5E5485 });
        }

        // 2. True circular glowing moon with subtle craters & stepped radial halo!
        let (mx, my) = (324, 86);
        radial_glow(fb, mx, my, 82, 0xFFB042, 42);
        radial_glow(fb, mx, my, 52, 0xFFE27A, 58);
        fill_circle(fb, mx, my, 30, 0xFFF2C2);
        fill_circle(fb, mx - 8, my - 6, 6, 0xEDD99F);
        fill_circle(fb, mx + 10, my + 7, 5, 0xE6CF91);
        fill_circle(fb, mx + 4, my - 12, 3, 0xEAD69B);

        // 3. Far silhouetted mountain ridges & distant gothic citadel spires (kept clear of left menu text!)
        for x in 0..SCREEN_W as i32 {
            let ridge = 188 + ((x as f32 * 0.018).sin() * 14.0) as i32 + ((x as f32 * 0.045).cos() * 6.0) as i32;
            fill_rect(fb, x, ridge, 1, SCREEN_H as i32 - ridge, 0x1A132B);
        }
        // Iconic right-side gothic cathedral spires framing the moon & Mage!
        for &(tx, th, w) in &[(262, 76, 20), (376, 134, 24), (424, 98, 28)] {
            fill_rect(fb, tx, 228 - th, w, th, 0x120D20);
            fill_rect(fb, tx + 2, 228 - th, 3, th, 0x281D42);
            draw_line(fb, tx + w / 2, 228 - th - 26, tx - 2, 228 - th, 2, 0x120D20);
            draw_line(fb, tx + w / 2, 228 - th - 26, tx + w + 2, 228 - th, 2, 0x120D20);
            fill_ellipse_alpha(fb, tx + w / 2, 228 - th - 6, w / 2, 14, 0x120D20, 256);
            let wcol = if (self.world.tick / 24 + tx as u32) % 3 == 0 { 0xFFD23F } else { 0xD9531A };
            fill_rect(fb, tx + w / 2 - 2, 228 - th + 16, 4, 12, wcol);
            radial_glow(fb, tx + w / 2, 228 - th + 22, 16, 0xFF9F43, 40);
            if th > 88 {
                fill_rect(fb, tx + w / 2 - 2, 228 - th + 42, 4, 10, wcol);
            }
        }

        // Smooth horizontal twilight ground mist rising gently behind the parapet
        for row in 0..32i32 {
            let t = row as f32 / 32.0;
            let a = (t * t * 62.0) as u32;
            fill_rect_alpha(fb, 0, 192 + row, SCREEN_W as i32, 1, 0x4C376E, a);
        }

        // 4. Foreground weathered stone parapet ledge
        fill_rect(fb, 0, 224, SCREEN_W as i32, 46, 0x110B1A);
        fill_rect(fb, 0, 224, SCREEN_W as i32, 3, 0x5C4D7D);
        fill_rect(fb, 0, 227, SCREEN_W as i32, 1, 0x2B2142);

        // Two glowing stone braziers framing our hero with radial warmth!
        for &fx in &[294, 412] {
            let fl = ((self.world.tick as f32 * 0.3 + fx as f32).sin() * 2.0) as i32;
            radial_glow(fb, fx, 206, 42 + fl * 2, 0xFF8838, 66);
            fill_rect(fb, fx - 6, 214, 12, 10, 0x2D233D);
            fill_ellipse_alpha(fb, fx, 209, 5, 6 + fl.max(0), 0xFF7B29, 250);
            fill_circle(fb, fx, 210, 3, 0xFFF7B8);
        }

        // Rising embers
        for m in 0..18u32 {
            let ex = ((m * 31 + 14) % (SCREEN_W as u32 - 20)) as i32 + 10;
            let ey = 230 - (((self.world.tick + m * 19) % 210) as i32);
            put_px(fb, ex, ey, if m % 2 == 0 { 0xFFD23F } else { 0xFF7B29 });
        }

        // Heroic bigger Amber Mage standing off-center overlooking the Citadel!
        draw_amber_mage(fb, 353, 224, false, true, false, false, false, false, 1, None, self.world.tick);

        // 5. Left-aligned cinematic title lockup & clean borderless floating menu!
        radial_glow(fb, 104, 62, 74, 0xFFB042, 24);
        draw_text_shadow(fb, 38, 36, "AMBER", 0xFFB042, 4);
        draw_text_shadow(fb, 38, 68, "MAGE", 0xFFF2C2, 4);
        fill_rect(fb, 38, 102, 168, 2, 0xFFB042);
        fill_circle(fb, 208, 103, 2, 0xFFF7B8);
        draw_text_shadow(fb, 38, 110, "CITADEL OF THE SEALS", 0xB8C6DB, 1);

        let labels: &[&str] = if self.meta.has_save {
            &["CONTINUE", "NEW GAME", "CONTROLS", "EXIT"]
        } else {
            &["NEW GAME", "CONTROLS", "EXIT"]
        };
        for (i, &lbl) in labels.iter().enumerate() {
            let sel = i as u8 == self.world.title_cursor;
            let y = 144 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 36, y - 3, 136, 13, 0xFFB042, 52);
                fill_circle(fb, 46, y + 3, 2, 0xFFF7B8);
                radial_glow(fb, 46, y + 3, 10, 0xFFD23F, 65);
            }
            draw_text_shadow(fb, 56, y, lbl, if sel { 0xFFF7B8 } else { 0x9C94B8 }, 1);
        }

        if self.meta.has_save {
            let st = format!("SAVE {}%  ·  SEALS {}/3  ·  RELICS {}", self.meta.completion_pct(self.world.rooms.len()), self.meta.seals_count(), self.meta.items_count());
            draw_text_shadow(fb, 38, 244, &st, 0xFFD23F, 1);
        } else {
            draw_text_shadow(fb, 38, 244, "UP/DOWN: SELECT   ENTER/Z: START", 0x9C94B8, 1);
        }

        if self.world.show_controls {
            fill_rect_alpha(fb, 46, 68, 388, 152, 0x07040E, 242);
            fill_rect(fb, 66, 68, 348, 1, 0x7CF3FF);
            fill_rect(fb, 66, 219, 348, 1, 0x7CF3FF);
            draw_text_shadow(fb, 198, 82, "CONTROLS", 0x7CF3FF, 2);
            draw_text_shadow(fb, 68, 110, "MOVE / AIM    : ARROWS / WASD / D-PAD", 0xECFCFF, 1);
            draw_text_shadow(fb, 68, 124, "JUMP          : Z / SPACE / CROSS", 0xECFCFF, 1);
            draw_text_shadow(fb, 68, 138, "CAST (CHARGE) : X / J / SQUARE", 0xECFCFF, 1);
            draw_text_shadow(fb, 68, 152, "STAFF SLASH   : C / L / TRIANGLE (DOWN=POGO!)", 0xFFD23F, 1);
            draw_text_shadow(fb, 68, 166, "DASH / NOVA   : SHIFT / R1  |  Q / E / L1", 0xFFB042, 1);
            draw_text_shadow(fb, 68, 180, "MENU / MAP    : ENTER/START | TAB/P/SELECT", 0x57E37A, 1);
            draw_text_shadow(fb, 68, 194, "SAVE / BUY    : UP AT SHRINE, SHOP, RELIC", 0xFFE26A, 1);
            draw_text_shadow(fb, 168, 208, "PRESS ANY KEY TO CLOSE", 0x9C94B8, 1);
        }
    }

    fn render_pause_menu(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 204);
        fill_rect(fb, 148, 46, 184, 1, 0xFFB042);
        fill_rect(fb, 148, 220, 184, 1, 0xFFB042);
        draw_text_shadow(fb, 196, 56, "PAUSED", 0xFFB042, 2);
        let room = &self.world.rooms[self.world.cur_room];
        draw_text_shadow(fb, 240 - room.name.len() as i32 * 3, 76, room.name, 0x7CF3FF, 1);

        let music_lbl = if self.audio.music_enabled { "MUSIC: ON" } else { "MUSIC: OFF" };
        let items = ["RESUME", "WORLD MAP", "RELICS & STATS", music_lbl, "RESPAWN AT SHRINE", "TITLE SCREEN"];
        for (i, &lbl) in items.iter().enumerate() {
            let sel = i as u8 == self.world.pause_cursor;
            let y = 98 + i as i32 * 18;
            if sel {
                fill_rect_alpha(fb, 150, y - 3, 180, 13, 0xFFB042, 56);
                fill_circle(fb, 158, y + 3, 2, 0xFFF7B8);
            }
            draw_text_shadow(fb, 168, y, lbl, if sel { 0xFFF7B8 } else { 0xB8C6DB }, 1);
        }
        draw_text_shadow(fb, 140, 206, "B: BACK  SEL/TAB: MAP  Z: OK", 0x9C94B8, 1);
    }

    fn render_stats_view(&self, fb: &mut [u32]) {
        fill_rect_alpha(fb, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 0x06040D, 228);
        fill_rect(fb, 36, 20, 408, 1, 0x7CF3FF);
        fill_rect(fb, 36, 250, 408, 1, 0x7CF3FF);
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
        draw_text_shadow(fb, 148, 234, "B/ENTER: BACK   SELECT/TAB: MAP", 0x9C94B8, 1);
    }
}
