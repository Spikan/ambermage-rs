//! Pure-collision physics, Ice-Skate, 360 aim preview, Frost Spikes wall-cling, and doors.

use crate::audio::Sfx;
use crate::rooms::RoomTile;
use crate::types::SpikeFace;
use crate::world::DoorSide;
use super::{
    CubeGame, CUBE_H, GRAVITY, HALF_W, MAX_FALL, SLIDE_FRAMES, SLIDE_SPD, TACKLE_FRAMES,
    TACKLE_SPD,
};

impl CubeGame {
    pub(super) fn compute_spike_face(&self, left: bool, right: bool, up: bool, down: bool) -> SpikeFace {
        if self.world.player.clinging_wall == -1 {
            return SpikeFace::Left;
        }
        if self.world.player.clinging_wall == 1 {
            return SpikeFace::Right;
        }
        if self.world.player.clinging_wall == 2 {
            return SpikeFace::Up;
        }
        let amag = (self.world.input.analog_x * self.world.input.analog_x
            + self.world.input.analog_y * self.world.input.analog_y)
            .sqrt();
        let (dx, dy) = if self.world.player.aiming || self.world.player.hold_charge > 0 {
            (self.world.player.aim_dx, self.world.player.aim_dy)
        } else if left || right || up || down || amag > 0.28 {
            Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left,
                right,
                up,
                down,
                self.world.player.facing_right,
            )
        } else if self.world.player.slide_timer > 0
            && (self.world.player.vx.abs() > 0.6 || self.world.player.vy.abs() > 0.6)
        {
            (self.world.player.vx, self.world.player.vy)
        } else {
            (if self.world.player.facing_right { 1.0 } else { -1.0 }, 0.0)
        };
        if dy.abs() > dx.abs() * 1.05 {
            if dy < 0.0 {
                SpikeFace::Up
            } else {
                SpikeFace::Down
            }
        } else if dx >= 0.0 {
            SpikeFace::Right
        } else {
            SpikeFace::Left
        }
    }


    pub(super) fn fire_slide(&mut self, heavy: bool, left_now: bool, right_now: bool) {
        self.world.progress.seen_flags |= 1 << 14;
        if !self.world.player.on_ground && self.world.player.clinging_wall == 0 {
            self.world.player.air_launches_left = self.world.player.air_launches_left.saturating_sub(1);
        }
        self.world.player.clinging_wall = 0;
        self.world.player.is_heavy_launch = heavy;
        let boost = self.world.progress.stats.launch_bonus;
        if heavy {
            let spd = SLIDE_SPD + boost;
            self.world.player.slide_timer = SLIDE_FRAMES;
            self.world.player.slide_cd = 10;
            self.world.player.vx = self.world.player.aim_dx * spd;
            self.world.player.vy = self.world.player.aim_dy * spd;
            if self.world.player.on_ground && self.world.player.vy > 0.0 {
                self.world.player.vy = 0.0;
                self.world.player.vx = (if self.world.player.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
            } else if self.world.player.on_ground && self.world.player.vy < -0.2 {
                self.world.player.on_ground = false;
                self.world.player.vy = self.world.player.vy.min(-2.4);
            }
            self.world.player.shade_glint = 12;
            self.world.player.squash = -0.35;
            self.world
                .fx.shockwaves
                .push((self.world.player.px, self.world.player.py - 12.0, 11, 0x9DEFFF));
        } else {
            let spd = TACKLE_SPD + boost * 0.75;
            self.world.player.slide_timer = TACKLE_FRAMES;
            self.world.player.slide_cd = 8;
            if self.world.player.on_ground && self.world.player.aim_dy < -0.25 {
                self.world.player.on_ground = false;
                self.world.player.vx = self.world.player.aim_dx * spd;
                self.world.player.vy = (self.world.player.aim_dy * spd).min(-2.4);
            } else if self.world.player.on_ground {
                let dir = if left_now && !right_now {
                    -1.0
                } else if right_now && !left_now {
                    1.0
                } else if self.world.player.aim_dx.abs() > 0.25 {
                    self.world.player.aim_dx.signum()
                } else if self.world.player.facing_right {
                    1.0
                } else {
                    -1.0
                };
                self.world.player.facing_right = dir > 0.0;
                self.world.player.vx = dir * spd;
                self.world.player.vy = 0.0;
            } else {
                self.world.player.vx = self.world.player.aim_dx * spd;
                self.world.player.vy = self.world.player.aim_dy * spd;
            }
            self.world.player.shade_glint = 8;
            self.world.player.squash = -0.26;
        }
        if self.world.player.vx > 0.2 {
            self.world.player.facing_right = true;
        } else if self.world.player.vx < -0.2 {
            self.world.player.facing_right = false;
        }
        self.spawn_dust(self.world.player.px, self.world.player.py, -self.world.player.vx.signum(), 4);
        self.audio.trigger(Sfx::Dash);
    }


    pub(super) fn resolve_x(&mut self) {
        let top = ((self.world.player.py - CUBE_H + 2.0) / 16.0).floor() as i32;
        let bot = ((self.world.player.py - 2.0) / 16.0).floor() as i32;
        if self.world.player.vx > 0.0 {
            let right = ((self.world.player.px + HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(right, ty) == RoomTile::Solid {
                    // Don't snag the front edge on the solid block supporting a skiable slope!
                    if ty == bot
                        && matches!(
                            self.tile_at(right - 1, ty),
                            RoomTile::SlopeUpRight
                        )
                        || matches!(
                            self.tile_at(right, ty - 1),
                            RoomTile::SlopeUpRight
                        )
                        || matches!(
                            self.tile_at((self.world.player.px / 16.0).floor() as i32, ty),
                            RoomTile::SlopeUpRight
                        )
                    {
                        continue;
                    }
                    self.world.player.px = right as f32 * 16.0 - HALF_W;
                    if self.world.player.spikes_out && !self.world.player.on_ground {
                        self.stick_to_wall(1);
                    } else if self.world.player.slide_timer > 0 && self.world.player.wall_hit_cd == 0 {
                        self.ricochet_x(-1.0);
                    } else if self.world.player.skating && self.world.player.vx > 4.2 && self.world.player.wall_hit_cd == 0 {
                        self.world.player.vx = -(self.world.player.vx * 0.80).max(3.4);
                        self.world.player.vy = -2.6;
                        self.world.player.on_ground = false;
                        self.world.player.spin_timer = 22;
                        self.world.player.wall_hit_cd = 10;
                        self.world.player.shade_glint = 10;
                        self.world.player.squash = -0.28;
                        self.world.fx.shake = self.world.fx.shake.max(2);
                        self.spawn_burst(self.world.player.px + HALF_W, self.world.player.py - 12.0, 0xE8FCFF, 8);
                        self.audio.trigger(Sfx::Deflect);
                    } else {
                        self.world.player.vx = 0.0;
                        self.world.player.skating = false;
                    }
                    break;
                }
            }
        } else if self.world.player.vx < 0.0 {
            let left = ((self.world.player.px - HALF_W) / 16.0).floor() as i32;
            for ty in top..=bot {
                if self.tile_at(left, ty) == RoomTile::Solid {
                    if ty == bot
                        && matches!(
                            self.tile_at(left + 1, ty),
                            RoomTile::SlopeUpLeft
                        )
                        || matches!(
                            self.tile_at(left, ty - 1),
                            RoomTile::SlopeUpLeft
                        )
                        || matches!(
                            self.tile_at((self.world.player.px / 16.0).floor() as i32, ty),
                            RoomTile::SlopeUpLeft
                        )
                    {
                        continue;
                    }
                    self.world.player.px = (left + 1) as f32 * 16.0 + HALF_W;
                    if self.world.player.spikes_out && !self.world.player.on_ground {
                        self.stick_to_wall(-1);
                    } else if self.world.player.slide_timer > 0 && self.world.player.wall_hit_cd == 0 {
                        self.ricochet_x(1.0);
                    } else if self.world.player.skating && self.world.player.vx < -4.2 && self.world.player.wall_hit_cd == 0 {
                        self.world.player.vx = (self.world.player.vx.abs() * 0.80).max(3.4);
                        self.world.player.vy = -2.6;
                        self.world.player.on_ground = false;
                        self.world.player.spin_timer = 22;
                        self.world.player.wall_hit_cd = 10;
                        self.world.player.shade_glint = 10;
                        self.world.player.squash = -0.28;
                        self.world.fx.shake = self.world.fx.shake.max(2);
                        self.spawn_burst(self.world.player.px - HALF_W, self.world.player.py - 12.0, 0xE8FCFF, 8);
                        self.audio.trigger(Sfx::Deflect);
                    } else {
                        self.world.player.vx = 0.0;
                        self.world.player.skating = false;
                    }
                    break;
                }
            }
        }
    }

    pub(super) fn stick_to_wall(&mut self, wall: i8) {
        self.world.player.clinging_wall = wall;
        self.world.player.skating = false;
        self.world.player.spike_face = match wall {
            -1 => SpikeFace::Left,
            1 => SpikeFace::Right,
            _ => SpikeFace::Up,
        };
        self.world.player.vx = 0.0;
        self.world.player.vy = 0.0;
        self.world.player.slide_timer = 0;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.shade_glint = 10;
        self.world.player.squash = -0.2;
        self.spawn_burst(
            if wall == 2 {
                self.world.player.px
            } else {
                self.world.player.px + wall as f32 * HALF_W
            },
            if wall == 2 {
                self.world.player.py - CUBE_H
            } else {
                self.world.player.py - 12.0
            },
            0xB8F8FF,
            8,
        );
        self.audio.trigger(Sfx::Deflect);
    }

    /// Minimum launch speed imparted by a 45-degree Ice Prism so a single
    /// bank-shot effortlessly climbs 8-10 tiles (~180 px) without a second jump!
    const PRISM_SPD: f32 = 9.0;

    /// Pure 90-degree mirror reflection across a 45-degree Ice Prism (`/` or `\`),
    /// shared by both live physics and the 360-degree Aim Preview.
    pub(super) fn reflect_prism(slash: bool, vx: f32, vy: f32) -> (f32, f32) {
        let (rx, ry) = if slash { (-vy, -vx) } else { (vy, vx) };
        let mag = rx.hypot(ry).max(0.001);
        let spd = vx.hypot(vy).max(Self::PRISM_SPD);
        (rx / mag * spd, ry / mag * spd)
    }

    /// Snap the Cube cleanly to a prism's axis while keeping its 20x24 hitbox
    /// completely clear of any adjacent solid ceiling, floor, or wall tiles.
    fn clamp_prism_clearance(&self, tx: i32, ty: i32, px: f32, py: f32) -> (f32, f32) {
        let mut x = px;
        let mut y = py;
        if self.tile_at(tx, ty - 1) == RoomTile::Solid {
            y = y.max(ty as f32 * 16.0 + CUBE_H);
        }
        if self.tile_at(tx, ty + 1) == RoomTile::Solid {
            y = y.min((ty + 1) as f32 * 16.0);
        }
        if self.tile_at(tx - 1, ty) == RoomTile::Solid {
            x = x.max(tx as f32 * 16.0 + HALF_W);
        }
        if self.tile_at(tx + 1, ty) == RoomTile::Solid {
            x = x.min((tx + 1) as f32 * 16.0 - HALF_W);
        }
        (x, y)
    }

    /// Check if a sliding Cube hits a 45-degree Ice Prism tile (2-point sweep prevents
    /// high-speed tunneling at `PRISM_SPD = 9.0`!) and redirect cleanly at 90 degrees!
    pub(super) fn check_prism_reflect(&mut self) -> bool {
        if self.world.player.slide_timer == 0 || self.world.player.wall_hit_cd > 0 {
            return false;
        }
        let cx = self.world.player.px;
        let cy = self.world.player.py - 12.0;
        let mx = cx - self.world.player.vx * 0.5;
        let my = cy - self.world.player.vy * 0.5;
        let mut hit = None;
        for (sx_p, sy_p) in [(mx, my), (cx, cy)] {
            let tx = (sx_p / 16.0).floor() as i32;
            let ty = (sy_p / 16.0).floor() as i32;
            let t = self.tile_at(tx, ty);
            if matches!(t, RoomTile::PrismSlash | RoomTile::PrismBackslash) {
                hit = Some((tx, ty, t));
                break;
            }
        }
        let Some((tx, ty, t)) = hit else {
            return false;
        };
        let slash = t == RoomTile::PrismSlash;
        let (nvx, nvy) = Self::reflect_prism(slash, self.world.player.vx, self.world.player.vy);
        let p_cx = tx as f32 * 16.0 + 8.0;
        let p_cy = ty as f32 * 16.0 + 8.0;
        let (sx, sy) = self.clamp_prism_clearance(tx, ty, p_cx, p_cy + 12.0);
        self.world.player.px = sx;
        self.world.player.py = sy;
        self.world.player.vx = nvx;
        self.world.player.vy = nvy;
        if nvx > 0.2 {
            self.world.player.facing_right = true;
        } else if nvx < -0.2 {
            self.world.player.facing_right = false;
        }
        self.world.player.on_ground = false;
        self.world.player.slide_timer = SLIDE_FRAMES;
        self.world.player.is_heavy_launch = true;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.wall_hit_cd = 7;
        self.world.player.shade_glint = 12;
        self.world.player.squash = -0.32;
        self.world.fx.hitstop = 2;
        self.world.fx.shake = 4;
        self.world.fx.shockwaves.push((p_cx, p_cy, 15, 0x9DEFFF));
        self.spawn_burst(p_cx, p_cy, 0xE8FCFF, 12);
        self.audio.trigger(Sfx::Deflect);
        true
    }

    /// Pure Ice Kicker launch calculation shared by live physics and `simulate_aim_preview`.
    pub(super) fn compute_ice_kicker(tile: RoomTile, vx: f32, fast: bool) -> Option<(f32, f32)> {
        if !fast {
            return None;
        }
        let dir = match tile {
            RoomTile::KickerRight if vx > 2.0 => 1.0,
            RoomTile::KickerLeft if vx < -2.0 => -1.0,
            _ => return None,
        };
        let t = ((vx.abs() - 2.0) / 4.6).clamp(0.0, 1.0);
        let speed = vx.abs().max(4.4).min(7.2);
        let vy = -(5.4 + t * 2.8);
        Some((dir * speed, vy))
    }

    /// One-way icy ski-jump kicker: walking slowly across does nothing, while
    /// holding Slick or dashing into it launches The Cube at a speed-scaled arc!
    pub(super) fn check_ice_kicker(&mut self) -> bool {
        if self.world.player.wall_hit_cd > 0 {
            return false;
        }
        let fast = self.world.player.skating || self.world.player.slide_timer > 0;
        let tx = (self.world.player.px / 16.0).floor() as i32;
        let ty = ((self.world.player.py - 4.0) / 16.0).floor() as i32;
        let Some((nvx, nvy)) = Self::compute_ice_kicker(self.tile_at(tx, ty), self.world.player.vx, fast) else {
            return false;
        };
        self.world.player.vx = nvx;
        self.world.player.vy = nvy;
        self.world.player.py = (ty as f32 * 16.0).min(self.world.player.py);
        self.world.player.on_ground = false;
        self.world.player.skating = true;
        self.world.player.slide_timer = 0;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.wall_hit_cd = 10;
        self.world.player.shade_glint = 10;
        self.world.player.squash = 0.44;
        self.world.fx.shake = self.world.fx.shake.max(2);
        self.world.fx.shockwaves.push((self.world.player.px, self.world.player.py - 6.0, 12, 0x70FFDF));
        self.spawn_burst(self.world.player.px, self.world.player.py - 4.0, 0x9DEFFF, 12);
        self.audio.trigger(Sfx::Jump);
        true
    }

    /// Shared wall ricochet velocity calculation for live physics and aim preview.
    pub(super) fn compute_wall_ricochet(dir: f32, vx: f32) -> f32 {
        dir * (vx.abs() * 0.88).max(3.6)
    }

    /// Shared floor bounce calculation for live physics and aim preview.
    pub(super) fn compute_floor_bounce(vy: f32, slide_timer: u8) -> Option<(f32, u8)> {
        if slide_timer > 0 && vy > 4.2 {
            Some((-vy * 0.65, slide_timer.min(8)))
        } else {
            None
        }
    }

    /// Shared ceiling bounce calculation for live physics and aim preview.
    pub(super) fn compute_ceiling_bounce(vy: f32, slide_timer: u8) -> Option<(f32, u8)> {
        if slide_timer > 0 && vy < -3.5 {
            Some((-vy * 0.72, slide_timer.min(10)))
        } else {
            None
        }
    }

    /// Shared per-frame slide drag & gravity step used by `simulate_aim_preview`.
    pub(super) fn step_slide_gravity(
        mut vx: f32,
        mut vy: f32,
        on_ground: bool,
        mut slide_timer: u8,
        skating: bool,
    ) -> (f32, f32, u8) {
        if on_ground {
            vx *= 0.985;
        }
        let grav = if slide_timer > 0 {
            slide_timer -= 1;
            GRAVITY * 0.58
        } else {
            if !on_ground {
                vx *= if skating { 0.988 } else { 0.94 };
            }
            GRAVITY
        };
        if vy.abs() > 0.25 || !on_ground {
            vy = (vy + grav).min(MAX_FALL);
        }
        (vx, vy, slide_timer)
    }

    pub(super) fn ricochet_x(&mut self, dir: f32) {
        self.world.player.wall_hit_cd = 6;
        self.world.player.vx = Self::compute_wall_ricochet(dir, self.world.player.vx);
        self.world.player.facing_right = dir > 0.0;
        self.world.player.slide_timer = (self.world.player.slide_timer + 6).min(SLIDE_FRAMES);
        self.world.player.shade_glint = 10;
        self.world.player.squash = -0.34;
        self.world.fx.hitstop = 2;
        self.world.fx.shake = 3;
        self.audio.trigger(Sfx::Land);
        self.spawn_burst(
            self.world.player.px - dir * HALF_W,
            self.world.player.py - 12.0,
            0x9DEFFF,
            7,
        );
    }

    pub(super) fn resolve_aim_dir(
        analog_x: f32,
        analog_y: f32,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        facing_right: bool,
    ) -> (f32, f32) {
        let amag = (analog_x * analog_x + analog_y * analog_y).sqrt();
        if amag > 0.22 {
            return (analog_x / amag, analog_y / amag);
        }
        let mut dx: f32 = if right && !left {
            1.0
        } else if left && !right {
            -1.0
        } else {
            0.0
        };
        let dy: f32 = if up && !down {
            -1.0
        } else if down && !up {
            1.0
        } else {
            0.0
        };
        if dx == 0.0 && dy == 0.0 {
            dx = if facing_right { 1.0 } else { -1.0 };
        }
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        (dx / len, dy / len)
    }

    /// Exact 1-frame trajectory simulator in logical world units.
    pub fn simulate_aim_preview(&self) -> (Vec<(f32, f32, bool)>, Option<(f32, f32)>) {
        let mut pts = Vec::with_capacity(28);
        let mut bounce_pt = None;
        let spd = SLIDE_SPD + self.world.progress.stats.launch_bonus;
        let mut px = self.world.player.px;
        let mut py = self.world.player.py;
        let mut vx = self.world.player.aim_dx * spd;
        let mut vy = self.world.player.aim_dy * spd;
        let mut on_ground = self.world.player.on_ground;
        if on_ground && vy > 0.0 {
            vy = 0.0;
            vx = (if self.world.player.aim_dx >= 0.0 { 1.0 } else { -1.0 }) * spd;
        } else if on_ground && vy < -0.2 {
            on_ground = false;
            vy = vy.min(-2.4);
        }
        let mut bounced = false;
        let mut prism_bounces = 0u8;
        let mut sim_prism_cd = 0u8;
        let mut sim_enemy_cd = 0u8;
        let cur = self.world.cur_room;
        let bumpers = &self.world.rooms[cur].bumpers;
        let barriers = &self.world.rooms[cur].barriers;
        let mut sim_slide_timer = SLIDE_FRAMES;
        let mut sim_skating = self.world.player.skating;

        for frame in 1..=36u8 {
            let (nvx, nvy, nst) =
                Self::step_slide_gravity(vx, vy, on_ground, sim_slide_timer, sim_skating);
            vx = nvx;
            vy = nvy;
            sim_slide_timer = nst;

            px += vx;
            sim_prism_cd = sim_prism_cd.saturating_sub(1);
            sim_enemy_cd = sim_enemy_cd.saturating_sub(1);
            if sim_prism_cd == 0 {
                let k_tx = (px / 16.0).floor() as i32;
                let k_ty = ((py - 4.0) / 16.0).floor() as i32;
                let kt = self.tile_at(k_tx, k_ty);
                let fast = sim_skating || sim_slide_timer > 0;
                if let Some((nvx, nvy)) = Self::compute_ice_kicker(kt, vx, fast) {
                    vx = nvx;
                    vy = nvy;
                    py = (k_ty as f32 * 16.0).min(py);
                    on_ground = false;
                    sim_skating = true;
                    sim_slide_timer = 0;
                    sim_prism_cd = 10;
                    bounced = true;
                    bounce_pt = Some((px, py - 6.0));
                    pts.push((px, py - 12.0, true));
                    continue;
                }
            }
            if !self.world.player.spikes_out {
                if let Some(bar) = barriers.iter().find(|bar| {
                    !bar.broken
                        && px + HALF_W > bar.x - bar.w * 0.5
                        && px - HALF_W < bar.x + bar.w * 0.5
                        && py > bar.y - bar.h
                        && (py - 22.0) < bar.y
                }) {
                    if !bounced {
                        let push = if px < bar.x { -1.0 } else { 1.0 };
                        px = if push < 0.0 {
                            bar.x - bar.w * 0.5 - HALF_W - 1.0
                        } else {
                            bar.x + bar.w * 0.5 + HALF_W + 1.0
                        };
                        vx = Self::compute_wall_ricochet(push, vx);
                        bounced = true;
                        bounce_pt = Some((bar.x, py - 12.0));
                    } else {
                        break;
                    }
                }
            }
            let top_r = ((py - CUBE_H + 2.0) / 16.0).floor() as i32;
            let bot_r = ((py - 2.0) / 16.0).floor() as i32;
            if vx > 0.0 {
                let right = ((px + HALF_W) / 16.0).floor() as i32;
                if (top_r..=bot_r).any(|ty| self.tile_at(right, ty) == RoomTile::Solid) {
                    px = right as f32 * 16.0 - HALF_W;
                    if self.world.player.spikes_out {
                        bounce_pt = Some((px + HALF_W, py - 12.0));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if !bounced {
                        vx = Self::compute_wall_ricochet(-1.0, vx);
                        bounced = true;
                        bounce_pt = Some((px + HALF_W, py - 12.0));
                    } else {
                        break;
                    }
                }
            } else if vx < 0.0 {
                let left = ((px - HALF_W) / 16.0).floor() as i32;
                if (top_r..=bot_r).any(|ty| self.tile_at(left, ty) == RoomTile::Solid) {
                    px = (left + 1) as f32 * 16.0 + HALF_W;
                    if self.world.player.spikes_out {
                        bounce_pt = Some((px - HALF_W, py - 12.0));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if !bounced {
                        vx = Self::compute_wall_ricochet(1.0, vx);
                        bounced = true;
                        bounce_pt = Some((px - HALF_W, py - 12.0));
                    } else {
                        break;
                    }
                }
            }

            let prev_y = py;
            py += vy;
            on_ground = false;
            let l_tx = ((px - HALF_W + 2.0) / 16.0).floor() as i32;
            let r_tx = ((px + HALF_W - 2.0) / 16.0).floor() as i32;
            if vy >= 0.0 {
                let bot = (py / 16.0).floor() as i32;
                for tx in l_tx..=r_tx {
                    let t = self.tile_at(tx, bot);
                    let hit_plat = t == RoomTile::Platform && prev_y <= bot as f32 * 16.0 + 4.0;
                    if t == RoomTile::Solid || hit_plat {
                        py = bot as f32 * 16.0;
                        if let Some((bvy, bst)) = Self::compute_floor_bounce(vy, 1.max(sim_slide_timer)) {
                            vy = bvy;
                            sim_slide_timer = sim_slide_timer.min(bst);
                            if !bounced {
                                bounced = true;
                                bounce_pt = Some((px, py));
                            }
                        } else {
                            vy = 0.0;
                            on_ground = true;
                        }
                        break;
                    } else if t == RoomTile::Spike {
                        py = bot as f32 * 16.0;
                        vy = -6.2;
                        if !bounced {
                            bounced = true;
                            bounce_pt = Some((px, py));
                        }
                        break;
                    }
                }
            } else {
                let top = ((py - CUBE_H) / 16.0).floor() as i32;
                if (l_tx..=r_tx).any(|tx| self.tile_at(tx, top) == RoomTile::Solid) {
                    py = (top + 1) as f32 * 16.0 + CUBE_H;
                    if self.world.player.spikes_out {
                        bounce_pt = Some((px, py - CUBE_H));
                        pts.push((px, py - 12.0, true));
                        break;
                    } else if let Some((bvy, bst)) = Self::compute_ceiling_bounce(vy, 1.max(sim_slide_timer)) {
                        vy = bvy;
                        sim_slide_timer = sim_slide_timer.min(bst);
                        if !bounced {
                            bounced = true;
                            bounce_pt = Some((px, py - CUBE_H));
                        }
                    } else {
                        vy = 0.0;
                    }
                }
            }

            let cy = py - 12.0;
            // 45-degree Ice Prism reflection in aim preview (supports up to 2 chained prism bounces!)
            let p_tx = (px / 16.0).floor() as i32;
            let p_ty = (cy / 16.0).floor() as i32;
            let pt = self.tile_at(p_tx, p_ty);
            if sim_prism_cd == 0
                && prism_bounces < 2
                && matches!(pt, RoomTile::PrismSlash | RoomTile::PrismBackslash)
            {
                let (nvx, nvy) = Self::reflect_prism(pt == RoomTile::PrismSlash, vx, vy);
                let (sx, sy) = self.clamp_prism_clearance(
                    p_tx,
                    p_ty,
                    p_tx as f32 * 16.0 + 8.0,
                    p_ty as f32 * 16.0 + 20.0,
                );
                px = sx;
                py = sy;
                vx = nvx;
                vy = nvy;
                on_ground = false;
                sim_slide_timer = SLIDE_FRAMES;
                sim_prism_cd = 7;
                prism_bounces += 1;
                bounced = true;
                bounce_pt = Some((px, py - 12.0));
                pts.push((px, py - 12.0, true));
                continue;
            }
            if !bounced {
                if let Some(b) = bumpers
                    .iter()
                    .find(|b| (px - b.x).hypot(cy - b.y) < b.r + 11.0)
                {
                    let (nvx, nvy) = Self::compute_bell_bounce(vx, vy, self.world.player.facing_right);
                    vx = nvx;
                    vy = nvy;
                    sim_slide_timer = 10;
                    bounced = true;
                    bounce_pt = Some((b.x, b.y));
                    pts.push((b.x, b.y, true));
                    continue;
                }
                if sim_enemy_cd == 0 {
                    let base_dmg = 2 + self.world.progress.stats.bonus_damage;
                    let mut hit = None;
                    for e in &self.world.enemies {
                        if !e.alive {
                            continue;
                        }
                        let (ehw, eh) = Self::enemy_hitbox(e.kind);
                        let ey_mid = if e.kind == crate::rooms::EnemyKind::CenserWisp {
                            e.y
                        } else {
                            e.y - eh * 0.5
                        };
                        if (px - e.x).abs() < HALF_W + ehw && (cy - ey_mid).abs() < 12.0 + eh * 0.5 {
                            let dx_foe = e.x - px;
                            let dy_foe = ey_mid - cy;
                            let spike_aligned = self.world.player.spikes_out
                                && match self.world.player.spike_face {
                                    SpikeFace::Right => dx_foe >= -4.0,
                                    SpikeFace::Left => dx_foe <= 4.0,
                                    SpikeFace::Down => dy_foe >= -4.0,
                                    SpikeFace::Up => dy_foe <= 4.0,
                                };
                            let b_dir = if px < e.x { -1.0 } else { 1.0 };
                            let from_above = (py - 5.0) < (e.y - eh + 6.0) && vy > 0.2;
                            let blocked_by_shield =
                                e.kind == crate::rooms::EnemyKind::ShieldAcolyte
                                    && ((px >= e.x) == e.facing_right)
                                    && !from_above
                                    && !spike_aligned;
                            let dmg = if blocked_by_shield {
                                0
                            } else if spike_aligned {
                                base_dmg + 2
                            } else {
                                base_dmg
                            };
                            let refreshes_air = e.kind == crate::rooms::EnemyKind::CenserWisp;
                            let will_kill = dmg > 0
                                && e.hp <= dmg
                                && e.kind != crate::rooms::EnemyKind::KilnWarden;
                            if let Some((nvx, nvy, st)) = Self::compute_enemy_bounce(
                                b_dir,
                                vx,
                                blocked_by_shield,
                                refreshes_air,
                                will_kill,
                            ) {
                                hit = Some((e.x, ey_mid, nvx, nvy, st));
                                break;
                            }
                        }
                    }
                    if let Some((ex, ey, nvx, nvy, st)) = hit {
                        vx = nvx;
                        vy = nvy;
                        sim_slide_timer = st;
                        sim_enemy_cd = 7;
                        bounced = true;
                        bounce_pt = Some((ex, ey));
                        pts.push((px, py - 12.0, true));
                        continue;
                    }
                }
            }

            if frame % 2 == 0 {
                pts.push((px, py - 12.0, bounced));
            }
        }
        (pts, bounce_pt)
    }

    pub(super) fn resolve_y(&mut self, prev_y: f32, drop_through: bool) {
        let left = ((self.world.player.px - HALF_W + 2.0) / 16.0).floor() as i32;
        let right = ((self.world.player.px + HALF_W - 2.0) / 16.0).floor() as i32;
        if self.world.player.vy >= 0.0 {
            let bot = (self.world.player.py / 16.0).floor() as i32;
            for tx in left..=right {
                let t = self.tile_at(tx, bot);
                let hit_plat =
                    t == RoomTile::Platform && !drop_through && prev_y <= bot as f32 * 16.0 + 4.0;
                if t == RoomTile::Solid || hit_plat {
                    self.world.player.py = bot as f32 * 16.0;
                    if let Some((bvy, bst)) =
                        Self::compute_floor_bounce(self.world.player.vy, self.world.player.slide_timer)
                    {
                        self.world.player.vy = bvy;
                        self.world.player.slide_timer = bst;
                        self.world.player.squash = -0.35;
                        self.audio.trigger(Sfx::Land);
                    } else {
                        self.world.player.vy = 0.0;
                        self.world.player.on_ground = true;
                        self.world.player.air_launches_left = self.max_air_launches();
                        self.world.player.bell_pitch_step = 0;
                    }
                    break;
                } else if t == RoomTile::Spike {
                    let spike_pogo = self.world.player.spikes_out
                        && self.world.player.spike_face == SpikeFace::Down;
                    self.world.player.py = bot as f32 * 16.0;
                    if self.world.player.slide_timer > 0 || spike_pogo {
                        self.world.player.vy = -6.2;
                        self.world.player.air_launches_left = self.max_air_launches();
                        self.audio.trigger(Sfx::Deflect);
                        self.spawn_burst(self.world.player.px, self.world.player.py - 2.0, 0x9DEFFF, 6);
                    } else if self.world.player.hurt_timer > 0 {
                        // Never tunnel through spikes into the solid floor beneath during i-frames!
                        self.world.player.vy = 0.0;
                        self.world.player.on_ground = true;
                    } else {
                        self.world.player.vy = 0.0;
                        self.hurt_player_dmg(1);
                    }
                    break;
                }
            }
        } else {
            let top = ((self.world.player.py - CUBE_H) / 16.0).floor() as i32;
            let hit_l = self.tile_at(left, top) == RoomTile::Solid;
            let hit_r = self.tile_at(right, top) == RoomTile::Solid;
            // Celeste-style ceiling corner nudge: if barely clipping 1..=5px of a single corner, slip around it!
            let nudged = if hit_l && !hit_r && self.world.player.slide_timer == 0 && !self.world.player.spikes_out {
                let overlap = (left + 1) as f32 * 16.0 - (self.world.player.px - HALF_W + 2.0);
                if overlap > 0.0 && overlap <= 5.5 {
                    self.world.player.px += overlap + 0.5;
                    true
                } else {
                    false
                }
            } else if hit_r && !hit_l && self.world.player.slide_timer == 0 && !self.world.player.spikes_out {
                let overlap = (self.world.player.px + HALF_W - 2.0) - right as f32 * 16.0;
                if overlap > 0.0 && overlap <= 5.5 {
                    self.world.player.px -= overlap + 0.5;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if !nudged {
                for tx in left..=right {
                    if self.tile_at(tx, top) == RoomTile::Solid {
                        self.world.player.py = (top + 1) as f32 * 16.0 + CUBE_H;
                        if self.world.player.spikes_out {
                            self.stick_to_wall(2);
                        } else if let Some((bvy, bst)) = Self::compute_ceiling_bounce(
                            self.world.player.vy,
                            self.world.player.slide_timer,
                        ) {
                            self.world.player.vy = bvy;
                            self.world.player.slide_timer = bst;
                            self.audio.trigger(Sfx::Land);
                        } else {
                            self.world.player.vy = 0.0;
                        }
                        break;
                    }
                }
            }
        }
    }

    /// Exact surface Y coordinate on a 45-degree skiable stone slope tile at world `px`.
    pub(super) fn slope_floor_y(tile: RoomTile, tx: i32, ty: i32, px: f32) -> Option<f32> {
        let u = (px - tx as f32 * 16.0).clamp(0.0, 16.0);
        match tile {
            RoomTile::SlopeUpRight => Some((ty + 1) as f32 * 16.0 - u),
            RoomTile::SlopeUpLeft => Some(ty as f32 * 16.0 + u),
            _ => None,
        }
    }

    /// Smoothly adheres The Cube to 45-degree stone slopes (`/` and `\`) and converts
    /// gravity into downhill acceleration when holding Slick!
    pub(super) fn resolve_slope(&mut self, was_ground: bool) -> Option<RoomTile> {
        if self.world.player.vy < -0.5 || self.world.player.clinging_wall != 0 {
            return None;
        }
        let tx = (self.world.player.px / 16.0).floor() as i32;
        let ty_min = ((self.world.player.py - 14.0) / 16.0).floor() as i32;
        let ty_max = ((self.world.player.py + 12.0) / 16.0).floor() as i32;

        let mut best: Option<(RoomTile, f32, f32)> = None;
        for ty in ty_min..=ty_max {
            let t = self.tile_at(tx, ty);
            let Some(fy) = Self::slope_floor_y(t, tx, ty, self.world.player.px) else {
                continue;
            };
            let dist = (self.world.player.py - fy).abs();
            let hit = if was_ground {
                self.world.player.py >= fy - 12.0 && self.world.player.py <= fy + 14.0
            } else {
                self.world.player.py >= fy - 3.0 && self.world.player.py <= fy + 12.0
            };
            if hit && best.map_or(true, |b| dist < b.2) {
                best = Some((t, fy, dist));
            }
        }

        let Some((tile, fy, _)) = best else {
            return None;
        };
        self.world.player.py = fy;
        self.world.player.vy = 0.0;
        self.world.player.on_ground = true;
        self.world.player.air_launches_left = self.max_air_launches();
        self.world.player.bell_pitch_step = 0;

        if self.world.player.skating || self.world.player.slide_timer > 0 {
            let downhill_dir = match tile {
                RoomTile::SlopeUpLeft => 1.0,
                RoomTile::SlopeUpRight => -1.0,
                _ => 0.0,
            };
            if downhill_dir != 0.0 {
                // Stronger Tiny Wings downhill pump!
                self.world.player.vx = (self.world.player.vx + downhill_dir * 0.55).clamp(-8.4, 8.4);
                // Landing cleanly from mid-air onto a downslope while Slick triggers a speed surge!
                if !was_ground && self.world.player.vx * downhill_dir > 1.2 {
                    self.world.player.vx =
                        (self.world.player.vx + downhill_dir * 1.45).clamp(-8.4, 8.4);
                    self.world.player.squash = -0.34;
                    self.world.player.shade_glint = 12;
                    self.world.fx.shake = self.world.fx.shake.max(2);
                    self.world
                        .fx
                        .shockwaves
                        .push((self.world.player.px, self.world.player.py - 4.0, 14, 0x9DEFFF));
                    self.spawn_burst(self.world.player.px, self.world.player.py - 2.0, 0xE8FCFF, 10);
                    self.audio.trigger_bounce(1);
                }
            }
            if self.world.player.vx.abs() > 4.2 && self.world.tick % 4 == 0 {
                self.spawn_dust(
                    self.world.player.px,
                    self.world.player.py,
                    -self.world.player.vx.signum() * 0.7,
                    1,
                );
            }
        }
        Some(tile)
    }

    pub(super) fn update_closed_gates(&mut self) {
        let cur = self.world.cur_room;
        let rw = self.world.rooms[cur].w as f32 * 16.0;
        let closed_doors: Vec<(DoorSide, usize)> = self.world.rooms[cur]
            .doors
            .iter()
            .filter(|d| self.is_door_link_closed(d))
            .map(|d| (d.side, d.pos))
            .collect();

        for (side, pos) in closed_doors {
            match side {
                DoorSide::Left => {
                    let in_span = self.world.player.py >= pos as f32 * 16.0
                        && self.world.player.py <= (pos + 5) as f32 * 16.0;
                    if in_span && self.world.player.px < 20.0 + HALF_W {
                        self.world.player.px = 20.0 + HALF_W;
                        if self.world.player.slide_timer > 0 && self.world.player.vx < 0.0 {
                            self.ricochet_x(1.0);
                        } else {
                            self.world.player.vx = self.world.player.vx.max(0.0);
                            self.world.player.skating = false;
                        }
                    }
                }
                DoorSide::Right => {
                    let in_span = self.world.player.py >= pos as f32 * 16.0
                        && self.world.player.py <= (pos + 5) as f32 * 16.0;
                    if in_span && self.world.player.px > rw - 20.0 - HALF_W {
                        self.world.player.px = rw - 20.0 - HALF_W;
                        if self.world.player.slide_timer > 0 && self.world.player.vx > 0.0 {
                            self.ricochet_x(-1.0);
                        } else {
                            self.world.player.vx = self.world.player.vx.min(0.0);
                            self.world.player.skating = false;
                        }
                    }
                }
                DoorSide::Up => {
                    let in_span = self.world.player.px >= pos as f32 * 16.0 - 12.0
                        && self.world.player.px <= (pos + 4) as f32 * 16.0 + 12.0;
                    if in_span && self.world.player.py < 24.0 + CUBE_H {
                        self.world.player.py = 24.0 + CUBE_H;
                        if self.world.player.vy < 0.0 {
                            self.world.player.vy = if self.world.player.slide_timer > 0 {
                                -self.world.player.vy * 0.75
                            } else {
                                0.0
                            };
                            self.audio.trigger(Sfx::Deflect);
                        }
                    }
                }
                DoorSide::Down => {}
            }
        }
    }

    pub(super) fn check_doors(&mut self, down_now: bool) {
        let cur = self.world.cur_room;
        let r = &self.world.rooms[cur];
        let (rw, rh) = (r.w as f32 * 16.0, r.h as f32 * 16.0);
        let floor_y = rh - 32.0;
        let px = self.world.player.px;
        let py = self.world.player.py;

        let hit = r
            .doors
            .iter()
            .find(|d| {
                if self.is_door_link_closed(d) {
                    return false;
                }
                match d.side {
                    DoorSide::Left => {
                        px <= HALF_W + 2.0
                            && py >= d.pos as f32 * 16.0
                            && py <= (d.pos + 5) as f32 * 16.0
                    }
                    DoorSide::Right => {
                        px >= rw - HALF_W - 2.0
                            && py >= d.pos as f32 * 16.0
                            && py <= (d.pos + 5) as f32 * 16.0
                    }
                    DoorSide::Up => {
                        py <= CUBE_H + 6.0
                            && px >= d.pos as f32 * 16.0 - 12.0
                            && px <= (d.pos + 4) as f32 * 16.0 + 12.0
                    }
                    DoorSide::Down => {
                        px >= d.pos as f32 * 16.0 - 8.0
                            && px <= (d.pos + 4) as f32 * 16.0 + 8.0
                            && (py > floor_y + 4.0 || (down_now && py >= floor_y - 2.0))
                    }
                }
            })
            .copied();

        if let Some(d) = hit {
            self.enter_room(d.target_room, d.spawn_x, d.spawn_y, Some(d.side.dir()));
        }
    }

    pub(super) fn has_ground_support(&self, x: f32, y: f32) -> bool {
        let tx = (x / 16.0).floor() as i32;
        let ty = (y / 16.0).floor() as i32;
        matches!(self.tile_at(tx, ty), RoomTile::Solid | RoomTile::Platform)
    }

}
