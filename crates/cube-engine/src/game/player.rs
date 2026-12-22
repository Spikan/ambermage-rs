//! Player horizontal movement, hold-to-Slick glide, wavedash, jump/wall-kick,
//! Frost Spikes, and 360° bullet-time aimed launch.

use crate::audio::Sfx;
use super::{CubeGame, AIM_HOLD_THRESHOLD, GRAVITY, JUMP_VEL, MAX_FALL, SKATE_SPD, WALK_SPD};

impl CubeGame {
    pub(super) fn step_horizontal_and_jump(
        &mut self,
        left_now: bool,
        right_now: bool,
        jump_now: bool,
        slick_now: bool,
        slow_step: bool,
    ) {
        // --- Horizontal Movement (Grip Walk vs. Hold-to-Slick Low-Friction Momentum!) ---
        let spike_drag = if self.world.player.spikes_out
            && self.world.player.on_ground
            && self.world.player.slide_timer == 0
        {
            0.78
        } else {
            1.0
        };
        let walk_spd = (WALK_SPD + self.world.progress.stats.skate_bonus * 0.45) * spike_drag;
        let skate_spd = (SKATE_SPD + self.world.progress.stats.skate_bonus) * spike_drag;
        let target_spd = if self.world.player.skating {
            skate_spd
        } else {
            walk_spd
        };

        if self.world.player.clinging_wall != 0 && !self.world.player.aiming && self.world.player.slide_timer == 0 {
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.skating = false;
        } else if self.world.player.aiming {
            // Synchronized 0.25x bullet-time drift
        } else if self.world.player.slide_timer > 0 {
            self.world.player.slide_timer -= 1;
            if self.world.tick % 2 == 0 {
                let acol = if self.world.player.is_heavy_launch {
                    0x9DEFFF
                } else {
                    0x4CE3FF
                };
                self.world
                    .fx.afterimages
                    .push((self.world.player.px, self.world.player.py, 8, acol));
            }
            if self.world.player.on_ground {
                let opposing =
                    (self.world.player.vx > 0.5 && left_now) || (self.world.player.vx < -0.5 && right_now);
                if opposing {
                    self.world.player.vx *= 0.78;
                    if self.world.tick % 3 == 0 {
                        self.spawn_dust(self.world.player.px, self.world.player.py, self.world.player.vx.signum(), 1);
                    }
                    if self.world.player.vx.abs() < 2.2 {
                        self.world.player.slide_timer = 0;
                    }
                } else {
                    self.world.player.vx *= if slick_now { 0.994 } else { 0.985 };
                    // Flowing out of a grounded Dash while holding Slick preserves full momentum!
                    if self.world.player.slide_timer == 0
                        && slick_now
                        && ((right_now && self.world.player.vx > 1.5)
                            || (left_now && self.world.player.vx < -1.5))
                    {
                        self.world.player.skating = true;
                    }
                }
            }
        } else if slick_now && self.world.player.on_ground {
            // Pure locked-input Slick mode on ground: The Cube freezes glossy and rides
            // pure physics (slopes, Dash, Kickers, Bells) with zero free walking or braking!
            self.world.player.vx *= 0.994;
            if self.world.player.vx.abs() < 0.12 {
                self.world.player.vx = 0.0;
            } else if self.world.tick % 5 == 0 {
                self.spawn_dust(
                    self.world.player.px,
                    self.world.player.py,
                    -self.world.player.vx.signum() * 0.6,
                    1,
                );
            }
        } else if right_now && !left_now {
            self.world.player.facing_right = true;
            if !self.world.player.on_ground && (self.world.player.skating || slick_now) {
                // Gentle mid-air feather control while preserving high Slick/ramp momentum!
                if self.world.player.vx < 0.0 {
                    self.world.player.vx *= 0.965;
                } else if self.world.player.vx < walk_spd {
                    self.world.player.vx = (self.world.player.vx + 0.16).min(walk_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx + 0.04).min(self.world.player.vx.max(walk_spd));
                }
            } else {
                // Crisp icy acceleration curve (reaches top speed in ~5 frames, snappy turnaround!)
                let accel = if self.world.player.vx < 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.44
                };
                if self.world.player.vx < target_spd {
                    self.world.player.vx = (self.world.player.vx + accel).min(target_spd);
                } else if self.world.player.on_ground {
                    // Forgiving momentum coast: releasing Slick bleeds speed smoothly instead of slamming to walk speed!
                    self.world.player.vx = (self.world.player.vx * 0.968).max(target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx - accel).max(target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px - 6.0, self.world.player.py, -0.7, 1);
            }
        } else if left_now && !right_now {
            self.world.player.facing_right = false;
            if !self.world.player.on_ground && (self.world.player.skating || slick_now) {
                if self.world.player.vx > 0.0 {
                    self.world.player.vx *= 0.965;
                } else if self.world.player.vx > -walk_spd {
                    self.world.player.vx = (self.world.player.vx - 0.16).max(-walk_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx - 0.04).max(self.world.player.vx.min(-walk_spd));
                }
            } else {
                let accel = if self.world.player.vx > 0.0 {
                    0.95
                } else if self.world.player.on_ground {
                    0.62
                } else {
                    0.44
                };
                if self.world.player.vx > -target_spd {
                    self.world.player.vx = (self.world.player.vx - accel).max(-target_spd);
                } else if self.world.player.on_ground {
                    self.world.player.vx = (self.world.player.vx * 0.968).min(-target_spd);
                } else {
                    self.world.player.vx = (self.world.player.vx + accel).min(-target_spd);
                }
            }
            if self.world.player.skating && self.world.player.on_ground && self.world.tick % 5 == 0 {
                self.spawn_dust(self.world.player.px + 6.0, self.world.player.py, 0.7, 1);
            }
        } else if self.world.player.on_ground {
            self.world.player.vx *= if self.world.player.skid_timer > 0 { 0.76 } else { 0.65 };
            if self.world.player.vx.abs() < 0.25 {
                self.world.player.vx = 0.0;
            }
        } else {
            // Mid-air Slick momentum decays very gently so ramp & launch jumps soar!
            self.world.player.vx *= if self.world.player.skating || slick_now {
                0.988
            } else {
                0.94
            };
        }

        // --- Jump / Skate Momentum Long-Jump / Wall-Kick ---
        if self.world.player.jump_buf > 0 && (self.world.player.coyote > 0 || self.world.player.clinging_wall != 0) {
            self.world.progress.seen_flags |= 1 << 13;
            self.world.player.aiming = false;
            self.world.player.hold_charge = 0;
            if self.world.player.clinging_wall == -1 {
                self.world.player.vx = walk_spd + 1.85;
                self.world.player.facing_right = true;
            } else if self.world.player.clinging_wall == 1 {
                self.world.player.vx = -(walk_spd + 1.85);
                self.world.player.facing_right = false;
            }
            self.world.player.clinging_wall = 0;
            self.world.player.vy = JUMP_VEL;
            self.world.player.on_ground = false;
            self.world.player.coyote = 0;
            self.world.player.jump_buf = 0;
            self.world.player.spin_timer = 0;
            if self.world.player.slide_timer > 0 {
                self.world.player.slide_timer = 0;
                // Ice Wavedash: jumping out of a grounded slide preserves speed as an aerial skate!
                if self.world.player.vx.abs() > 2.8 {
                    self.world.player.skating = true;
                }
                self.world.player.vx = self.world.player.vx.clamp(-5.4, 5.4);
            }
            self.world.player.squash = 0.34;
            self.audio.trigger(Sfx::Jump);
            self.spawn_dust(
                self.world.player.px,
                self.world.player.py,
                if self.world.player.skating {
                    -self.world.player.vx.signum()
                } else {
                    0.0
                },
                if self.world.player.skating { 5 } else { 3 },
            );
        }
        if !jump_now
            && self.world.player.vy < -2.6
            && self.world.player.slide_timer == 0
            && !self.world.player.skating
            && self.world.player.wall_hit_cd == 0
        {
            self.world.player.vy *= 0.80;
        }
        if self.world.player.clinging_wall != 0 {
            self.world.player.vy = 0.0;
        } else if !self.world.player.aiming
            && (self.world.player.slide_timer == 0
                || self.world.player.vy.abs() > 0.25
                || !self.world.player.on_ground)
        {
            // Tiny Wings active dive: holding Slick near apex/descent slams you into downslopes
            // without chopping fresh upward Kicker or Bell launch arcs!
            let diving = slick_now
                && !self.world.player.on_ground
                && self.world.player.vy > -1.2
                && self.world.player.wall_hit_cd == 0;
            let grav_mult = if self.world.player.slide_timer > 0 {
                0.58
            } else if diving {
                1.95
            } else if self.world.player.vy.abs() < 1.1 && jump_now {
                0.55
            } else if self.world.player.vy > 1.2 {
                1.14
            } else {
                1.0
            };
            let max_fall = if diving {
                MAX_FALL * 1.25
            } else {
                MAX_FALL
            };
            self.world.player.vy = (self.world.player.vy + GRAVITY * grav_mult).min(max_fall);
        } else if self.world.player.aiming && slow_step && !self.world.player.on_ground {
            self.world.player.vy = (self.world.player.vy + GRAVITY).min(MAX_FALL);
        }

    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_spikes_and_aim(
        &mut self,
        spikes_held: bool,
        slide_edge: bool,
        slide_now: bool,
        cancel_edge: bool,
        left_now: bool,
        right_now: bool,
        up_now: bool,
        down_now: bool,
    ) {
        let was_spikes = self.world.player.spikes_out;
        self.world.player.spikes_out = self.world.progress.spikes_unlocked && spikes_held;
        if !self.world.player.spikes_out {
            self.world.player.clinging_wall = 0;
        } else {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
        if self.world.player.spikes_out && !was_spikes {
            self.world.player.spin_timer = 0;
            self.world.player.shade_glint = 10;
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xB8F8FF, 8);
            self.audio.trigger(Sfx::SpikesOut);
        } else if !self.world.player.spikes_out && was_spikes {
            self.audio.trigger(Sfx::UiCancel);
        }

        // --- QUICK-TAP ICE TACKLE (< 8f) vs. HOLD BULLET-TIME AIMED LAUNCH (>= 8f) ---
        let can_start_slide = self.world.player.on_ground
            || self.world.player.clinging_wall != 0
            || self.world.player.air_launches_left > 0;

        if slide_edge
            && self.world.player.slide_cd == 0
            && !self.world.player.aiming
            && self.world.player.hold_charge == 0
            && can_start_slide
        {
            self.world.player.hold_charge = 1;
            let (ax, ay) = Self::resolve_aim_dir(
                self.world.input.analog_x,
                self.world.input.analog_y,
                left_now,
                right_now,
                up_now,
                down_now,
                self.world.player.facing_right,
            );
            self.world.player.aim_dx = ax;
            self.world.player.aim_dy = ay;
        } else if self.world.player.hold_charge > 0 && !self.world.player.aiming {
            if slide_now {
                let (ax, ay) = Self::resolve_aim_dir(
                    self.world.input.analog_x,
                    self.world.input.analog_y,
                    left_now,
                    right_now,
                    up_now,
                    down_now,
                    self.world.player.facing_right,
                );
                self.world.player.aim_dx = ax;
                self.world.player.aim_dy = ay;
                self.world.player.hold_charge += 1;
                if self.world.player.hold_charge >= AIM_HOLD_THRESHOLD {
                    self.world.player.hold_charge = 0;
                    if self.has_power("aim_launch") {
                        self.world.player.aiming = true;
                        self.world.player.aim_ticks = 0;
                        self.world.player.squash = -0.25;
                        self.world.player.shade_glint = 6;
                        self.audio.trigger(Sfx::UiMove);
                    } else {
                        // Before remembering Aimed Launch, holding Dash simply fires a crisp Tap-Dash Tackle!
                        self.fire_slide(false, left_now, right_now);
                    }
                }
            } else {
                self.world.player.hold_charge = 0;
                self.fire_slide(false, left_now, right_now);
            }
        } else if self.world.player.aiming {
            if cancel_edge {
                self.world.player.aiming = false;
                self.world.player.aim_ticks = 0;
                self.audio.trigger(Sfx::UiCancel);
            } else {
                self.world.player.aim_ticks = self.world.player.aim_ticks.saturating_add(1);
                if slide_now {
                    let (ax, ay) = Self::resolve_aim_dir(
                        self.world.input.analog_x,
                        self.world.input.analog_y,
                        left_now,
                        right_now,
                        up_now,
                        down_now,
                        self.world.player.facing_right,
                    );
                    self.world.player.aim_dx = ax;
                    self.world.player.aim_dy = ay;
                    if ax > 0.1 {
                        self.world.player.facing_right = true;
                    } else if ax < -0.1 {
                        self.world.player.facing_right = false;
                    }
                }
                if !slide_now || self.world.player.aim_ticks >= 96 {
                    self.world.player.aiming = false;
                    self.fire_slide(true, left_now, right_now);
                }
            }
        }

        if self.world.player.spikes_out {
            self.world.player.spike_face =
                self.compute_spike_face(left_now, right_now, up_now, down_now);
        }
    }


    pub(super) fn step_slick_mode(&mut self, slick_now: bool) {
        if slick_now {
            if !self.world.player.skating && self.world.player.clinging_wall == 0 && !self.world.player.aiming {
                self.world.player.skating = true;
                self.world.player.shade_glint = 7;
                if self.world.player.on_ground {
                    self.spawn_dust(
                        self.world.player.px,
                        self.world.player.py,
                        if self.world.player.vx >= 0.0 { -1.0 } else { 1.0 },
                        4,
                    );
                    self.audio.trigger(Sfx::Skate);
                }
            }
        } else if self.world.player.on_ground && self.world.player.skating {
            self.world.player.skating = false;
            if self.world.player.vx.abs() > 3.0 {
                self.world.player.skid_timer = 5;
                self.spawn_dust(
                    self.world.player.px,
                    self.world.player.py,
                    self.world.player.vx.signum(),
                    4,
                );
                self.audio.trigger(Sfx::Land);
            }
        }
    }
}
