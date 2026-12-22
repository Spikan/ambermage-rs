//! Enemies, Kiln Warden boss AI, Tarnished Bells, Rime Barriers, urns, projectiles, and pickups.

use crate::audio::Sfx;
use crate::rooms::{EnemyKind, RoomTile, TILE};
use crate::types::{DamagePop, Mode, Pickup, PickupKind, Projectile, SpikeFace};
use super::{CubeGame, HALF_W};

impl CubeGame {
    pub(super) fn trigger_bell_clapper_aoe(&mut self, bx: f32, by: f32) {
        if !self.world.progress.stats.bell_shockwave {
            return;
        }
        self.world.fx.shockwaves.push((bx, by, 20, 0xFFE27A));
        let mut hits = Vec::new();
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if e.alive && (e.x - bx).hypot((e.y - 12.0) - by) < 88.0 {
                hits.push((ei, e.x, e.y - 12.0));
            }
        }
        for (ei, ex, ey) in hits {
            self.damage_enemy(ei, 2, ex, ey);
        }
    }


    /// Intentional, momentum-preserving bell bounce shared by live physics and aim preview:
    /// always gives a reliable upward arc and preserves horizontal travel direction
    /// instead of knocking the player backward off a grazing side hit.
    pub(super) fn compute_bell_bounce(vx: f32, vy: f32, facing_right: bool) -> (f32, f32) {
        let dir = if vx.abs() > 0.35 {
            vx.signum()
        } else if facing_right {
            1.0
        } else {
            -1.0
        };
        if vx.abs() > 4.0 && vy.abs() < 2.2 {
            // Fast horizontal chain through a bell: carry momentum forward with a crisp lift!
            (dir * vx.abs().clamp(4.8, 6.2), -4.6)
        } else if vy > 0.5 && vx.abs() < 1.2 {
            // Straight drop pogo onto a bell: high vertical spring with light control.
            (vx * 0.4, -7.6)
        } else {
            // Standard upward-and-onward bell vault!
            (dir * vx.abs().clamp(3.6, 5.2), -6.8)
        }
    }

    /// Half-width and height of an enemy collision body, shared by live combat and aim preview.
    pub(super) fn enemy_hitbox(kind: EnemyKind) -> (f32, f32) {
        match kind {
            EnemyKind::KilnWarden => (19.0, 38.0),
            EnemyKind::KilnBrute => (14.0, 28.0),
            EnemyKind::ShieldAcolyte => (11.0, 24.0),
            EnemyKind::AshHusk => (10.0, 13.0),
            EnemyKind::CenserWisp => (10.0, 16.0),
        }
    }

    /// Shared enemy bounce response for live combat and `simulate_aim_preview`.
    /// Returns `Some((vx, vy, slide_timer))` on rebound, or `None` when cleaving through defeated fodder.
    pub(super) fn compute_enemy_bounce(
        bounced_dir: f32,
        vx: f32,
        blocked_by_shield: bool,
        refreshes_air: bool,
        will_kill: bool,
    ) -> Option<(f32, f32, u8)> {
        if blocked_by_shield {
            Some((bounced_dir * 4.4, -2.8, 10))
        } else if refreshes_air {
            Some((bounced_dir * 5.2, -4.6, 16))
        } else if will_kill && vx.abs() > 1.5 {
            None
        } else {
            Some((bounced_dir * 5.2, -3.6, 16))
        }
    }

    pub(super) fn update_bumpers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.player.py - 12.0;
        let mut hit = None;
        for b in &mut self.world.rooms[cur].bumpers {
            if b.hit_flash > 0 {
                b.hit_flash -= 1;
            }
            let dx = self.world.player.px - b.x;
            let dy = cy - b.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < b.r + 11.0 && b.hit_flash == 0 {
                b.hit_flash = 12;
                hit = Some((b.x, b.y));
            }
        }
        if let Some((bx, by)) = hit {
            let (nvx, nvy) = Self::compute_bell_bounce(
                self.world.player.vx,
                self.world.player.vy,
                self.world.player.facing_right,
            );
            self.world.player.vx = nvx;
            self.world.player.vy = nvy;
            self.world.player.on_ground = false;
            self.world.player.slide_timer = 10;
            self.world.player.is_heavy_launch = false;
            self.world.player.air_launches_left = self.max_air_launches();
            self.world.player.shade_glint = 12;
            self.world.player.squash = 0.34;
            self.world.fx.hitstop = 2;
            self.world.fx.shake = 3;
            self.world.fx.shockwaves.push((bx, by, 15, 0xFFF2A6));
            self.spawn_burst(bx, by, 0x9DEFFF, 10);
            let pitch = self.world.player.bell_pitch_step.min(8);
            self.world.player.bell_pitch_step = (self.world.player.bell_pitch_step + 1).min(8);
            self.audio.trigger_bounce(pitch);
            self.trigger_bell_clapper_aoe(bx, by);
        }
    }

    pub(super) fn update_rime_barriers(&mut self) {
        let cur = self.world.cur_room;
        let cy = self.world.player.py - 12.0;
        let mut shattered = Vec::new();
        let mut bumped = Vec::new();
        for b in &mut self.world.rooms[cur].barriers {
            if b.broken {
                continue;
            }
            if b.shake > 0 {
                b.shake -= 1;
            }
            let left = b.x - b.w * 0.5;
            let right = b.x + b.w * 0.5;
            let top = b.y - b.h;
            let overlap_x = self.world.player.px + HALF_W > left && self.world.player.px - HALF_W < right;
            let overlap_y = self.world.player.py > top && cy - 10.0 < b.y;
            if overlap_x && overlap_y {
                if self.world.player.slide_timer > 0 && self.world.player.spikes_out {
                    b.broken = true;
                    shattered.push((b.id, b.x, b.y - b.h * 0.5));
                } else {
                    b.shake = 10;
                    let push = if self.world.player.px < b.x { -1.0 } else { 1.0 };
                    self.world.player.px = if push < 0.0 {
                        left - HALF_W - 1.0
                    } else {
                        right + HALF_W + 1.0
                    };
                    if self.world.player.slide_timer > 0 {
                        bumped.push(push);
                    } else {
                        self.world.player.vx = 0.0;
                        self.world.player.skating = false;
                    }
                }
            }
        }
        for (bid, bx, by) in shattered {
            self.world.progress.broken_crystals_mask |= 1u32 << bid;
            self.world.fx.hitstop = 5;
            self.world.fx.shake = 7;
            self.world.fx.shockwaves.push((bx, by, 18, 0xA8F8FF));
            self.spawn_burst(bx, by, 0x7CF3FF, 20);
            self.audio.trigger(Sfx::Shatter);
            self.sync_save();
        }
        for push in bumped {
            self.ricochet_x(push);
            self.audio.trigger(Sfx::Deflect);
        }
    }

    pub(super) fn update_urns_and_levers(&mut self) {
        if self.world.player.slide_timer == 0 {
            return;
        }
        let cur = self.world.cur_room;
        let px = self.world.player.px;
        let py = self.world.player.py;

        let mut broken_urns = Vec::new();
        for u in &mut self.world.rooms[cur].urns {
            if !u.broken && (px - u.x).abs() < HALF_W + 10.0 && (py - u.y).abs() < 24.0 {
                u.broken = true;
                broken_urns.push((u.x, u.y));
            }
        }
        let coin_mult = if self.world.progress.stats.double_gold { 4 } else { 2 };
        for (ux, uy) in broken_urns {
            self.spawn_burst(ux, uy - 8.0, 0xC99A49, 10);
            self.audio.trigger(Sfx::Shatter);
            for k in 0..coin_mult {
                let spread = k as f32 - (coin_mult as f32 - 1.0) * 0.5;
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ux,
                    y: uy - 10.0,
                    vx: spread * 1.85,
                    vy: -4.2,
                    life: 540,
                });
            }
        }

        let hit_lever = self.world.rooms[cur]
            .levers
            .iter()
            .find(|lv| {
                (self.world.progress.gates_open & (1u8 << lv.flag_id)) == 0
                    && (px - lv.x).abs() < HALF_W + 12.0
                    && (py - lv.y).abs() < 28.0
            })
            .map(|lv| lv.flag_id);
        if let Some(fid) = hit_lever {
            self.pull_gate_lever(fid);
        }
    }


    pub(super) fn update_enemies(&mut self) {
        let r = &self.world.rooms[self.world.cur_room];
        let (rw, rh) = (r.w as i32, r.h as i32);
        let room_w = (rw * TILE) as f32;
        let floor_y = (rh - 2) as f32 * 16.0;
        let px = self.world.player.px;
        let py = self.world.player.py;
        let sliding = self.world.player.slide_timer > 0;
        let base_dmg =
            (if self.world.player.is_heavy_launch { 2 } else { 1 }) + self.world.progress.stats.bonus_damage;

        let mut wall_turn = vec![false; self.world.enemies.len()];
        for (ei, e) in self.world.enemies.iter().enumerate() {
            if !e.alive || matches!(e.kind, EnemyKind::CenserWisp | EnemyKind::KilnWarden) {
                continue;
            }
            let dir = if e.vx >= 0.0 { 1.0 } else { -1.0 };
            let ahead_x = e.x + dir * 13.0;
            let wall_hit = self.tile_at(
                (ahead_x / 16.0).floor() as i32,
                ((e.y - 8.0) / 16.0).floor() as i32,
            ) == RoomTile::Solid;
            let ledge_drop = !self.has_ground_support(ahead_x, e.y + 2.0);
            wall_turn[ei] = wall_hit || ledge_drop || ahead_x < 28.0 || ahead_x > room_w - 28.0;
        }

        let mut shots = Vec::new();
        let mut hit_event = None;
        let mut hurt_player = false;
        let mut slam_fx = None;

        for (ei, e) in self.world.enemies.iter_mut().enumerate() {
            if !e.alive {
                continue;
            }
            if e.hurt_flash > 0 {
                e.hurt_flash -= 1;
            }
            if e.stagger > 0 {
                e.stagger -= 1;
                continue;
            }
            e.timer = e.timer.wrapping_add(1);
            e.telegraph = false;

            match e.kind {
                EnemyKind::AshHusk => {
                    if e.vx.abs() < 0.2 {
                        e.vx = if e.facing_right { 0.72 } else { -0.72 };
                    }
                    if wall_turn[ei] {
                        e.vx = -e.vx;
                    }
                    e.facing_right = e.vx >= 0.0;
                    e.x = (e.x + e.vx).clamp(26.0, room_w - 26.0);
                }
                EnemyKind::CenserWisp => {
                    let dx = px - e.x;
                    let dy = (py - 18.0) - e.y;
                    let d = (dx * dx + dy * dy).sqrt().max(1.0);
                    if d < 185.0 {
                        e.x = (e.x + (dx / d) * 0.42).clamp(28.0, room_w - 28.0);
                        e.y = (e.y + (dy / d) * 0.32).clamp(38.0, floor_y - 18.0);
                    } else {
                        e.x = (e.x + (e.timer as f32 * 0.04).cos() * 0.35)
                            .clamp(28.0, room_w - 28.0);
                    }
                }
                EnemyKind::ShieldAcolyte => {
                    if e.timer % 52 == 0 {
                        e.facing_right = px >= e.x;
                    }
                    let cyc = e.timer % 124;
                    e.telegraph = (72..98).contains(&cyc);
                    if cyc == 98 {
                        let dir = if e.facing_right { 1.0 } else { -1.0 };
                        shots.push(Projectile {
                            x: e.x + dir * 11.0,
                            y: e.y - 14.0,
                            vx: dir * 1.9,
                            vy: 0.0,
                            damage: 1,
                            size: 6,
                            color: 0xFF9F43,
                            friendly: false,
                            life: 165,
                        });
                    }
                }
                EnemyKind::KilnBrute => {
                    let cyc = e.timer % 136;
                    e.telegraph = (76..110).contains(&cyc);
                    if cyc < 76 {
                        if e.vx.abs() < 0.15 {
                            e.vx = if px >= e.x { 0.42 } else { -0.42 };
                        }
                        if wall_turn[ei] {
                            e.vx = -e.vx;
                        }
                        e.x = (e.x + e.vx).clamp(32.0, room_w - 32.0);
                    } else if cyc == 110 {
                        slam_fx = Some((e.x, e.y));
                        for dir in [-1.0f32, 1.0f32] {
                            shots.push(Projectile {
                                x: e.x + dir * 14.0,
                                y: e.y - 6.0,
                                vx: dir * 2.0,
                                vy: 0.0,
                                damage: 1,
                                size: 7,
                                color: 0xFF6B2B,
                                friendly: false,
                                life: 150,
                            });
                        }
                    }
                }
                EnemyKind::KilnWarden => {
                    let enrage = e.hp <= e.max_hp / 2;
                    let period = if enrage { 122 } else { 146 };
                    let cyc = e.timer % period;
                    let jump_at = if enrage { 44 } else { 52 };
                    let fire_at = if enrage { 96 } else { 114 };
                    e.facing_right = px >= e.x;
                    e.telegraph = (jump_at - 30..jump_at).contains(&cyc)
                        || (fire_at - 28..fire_at).contains(&cyc);
                    if e.y < floor_y || e.vy < 0.0 {
                        e.vy = (e.vy + 0.27).min(6.0);
                        e.y += e.vy;
                        if e.y >= floor_y {
                            e.y = floor_y;
                            e.vy = 0.0;
                            e.vx *= 0.2;
                            slam_fx = Some((e.x, floor_y));
                            // Phase 1 & Phase 2 landing ember shockwaves along the floor!
                            let spd = if enrage { 2.65 } else { 1.95 };
                            for dir in [-1.0f32, 1.0f32] {
                                shots.push(Projectile {
                                    x: e.x + dir * 18.0,
                                    y: floor_y - 6.0,
                                    vx: dir * spd,
                                    vy: 0.0,
                                    damage: 1,
                                    size: 7,
                                    color: if enrage { 0xFFD23F } else { 0xFF6B2B },
                                    friendly: false,
                                    life: 165,
                                });
                            }
                        }
                    } else if !e.telegraph {
                        let step = if px >= e.x { 0.45 } else { -0.45 };
                        e.vx = step;
                    } else {
                        e.vx *= 0.80;
                    }
                    e.x = (e.x + e.vx).clamp(44.0, room_w - 44.0);
                    if cyc == jump_at {
                        e.vy = -5.7;
                        e.vx = (if px < e.x { -1.0 } else { 1.0 })
                            * if enrage { 2.2 } else { 1.75 };
                    } else if cyc == fire_at {
                        let ang = ((py - 12.0) - (e.y - 24.0)).atan2(px - e.x);
                        let spread: &[f32] = if enrage {
                            &[-0.30, 0.0, 0.30]
                        } else {
                            &[-0.22, 0.22]
                        };
                        for &off in spread {
                            shots.push(Projectile {
                                x: e.x,
                                y: e.y - 24.0,
                                vx: (ang + off).cos() * 2.1,
                                vy: (ang + off).sin() * 2.1,
                                damage: 1,
                                size: 7,
                                color: 0xFF7B29,
                                friendly: false,
                                life: 190,
                            });
                        }
                    }
                }
            }

            let (ehw, eh) = Self::enemy_hitbox(e.kind);
            let ey_mid = if e.kind == EnemyKind::CenserWisp {
                e.y
            } else {
                e.y - eh * 0.5
            };
            if (px - e.x).abs() < HALF_W + ehw && ((py - 12.0) - ey_mid).abs() < 12.0 + eh * 0.5 {
                let dx_foe = e.x - px;
                let dy_foe = ey_mid - (py - 12.0);
                let spike_aligned = self.world.player.spikes_out
                    && match self.world.player.spike_face {
                        SpikeFace::Right => dx_foe >= -4.0,
                        SpikeFace::Left => dx_foe <= 4.0,
                        SpikeFace::Down => dy_foe >= -4.0,
                        SpikeFace::Up => dy_foe <= 4.0,
                    };
                if sliding || spike_aligned {
                    if self.world.player.enemy_hit_cd == 0 {
                        let b_dir = if px < e.x { -1.0 } else { 1.0 };
                        let from_above = (py - 5.0) < (e.y - eh + 6.0) && self.world.player.vy > 0.2;
                        let blocked_by_shield = e.kind == EnemyKind::ShieldAcolyte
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
                        let refreshes_air = e.kind == EnemyKind::CenserWisp;
                        hit_event = Some((ei, e.x, ey_mid, dmg, b_dir, refreshes_air));
                    }
                } else {
                    hurt_player = true;
                }
            }
        }
        self.world.projectiles.extend(shots);

        if let Some((sx, sy)) = slam_fx {
            self.world.fx.shake = self.world.fx.shake.max(4);
            self.world.fx.shockwaves.push((sx, sy - 3.0, 12, 0xFF8838));
        }

        if let Some((ei, ex, ey, dmg, bounced_dir, refreshes_air)) = hit_event {
            self.world.player.enemy_hit_cd = 7;
            if refreshes_air {
                self.world.player.air_launches_left = self.max_air_launches();
            }
            let will_kill = dmg > 0
                && self
                    .world
                    .enemies
                    .get(ei)
                    .map(|e| e.hp <= dmg && e.kind != EnemyKind::KilnWarden)
                    .unwrap_or(false);
            if let Some((nvx, nvy, st)) = Self::compute_enemy_bounce(
                bounced_dir,
                self.world.player.vx,
                dmg == 0,
                refreshes_air,
                will_kill,
            ) {
                self.world.player.vx = nvx;
                self.world.player.vy = nvy;
                self.world.player.slide_timer = st;
            } else {
                // Cleave straight through defeated fodder instead of bouncing backward!
                self.world.player.slide_timer = self.world.player.slide_timer.max(8);
            }
            if dmg == 0 {
                self.world.player.shade_glint = 8;
                self.world.fx.hitstop = 3;
                self.world.fx.shake = 3;
                if let Some(e) = self.world.enemies.get_mut(ei) {
                    e.stagger = 10;
                }
                self.spawn_burst(ex + bounced_dir * 8.0, ey, 0xFFE27A, 8);
                self.audio.trigger(Sfx::Deflect);
            } else {
                self.world.player.shade_glint = 12;
                self.world.fx.hitstop = 4;
                self.world.fx.shake = 5;
                self.damage_enemy(ei, dmg, ex, ey);
                if refreshes_air {
                    self.trigger_bell_clapper_aoe(ex, ey);
                }
            }
        } else if hurt_player {
            self.hurt_player_dmg(1);
        }
    }

    pub(super) fn damage_enemy(&mut self, ei: usize, dmg: i32, ex: f32, ey: f32) {
        let mut killed = false;
        let mut is_boss = false;
        let mut entered_p2 = false;
        let mut dead_kind = EnemyKind::AshHusk;
        if let Some(e) = self.world.enemies.get_mut(ei) {
            if !e.alive {
                return;
            }
            is_boss = e.kind == EnemyKind::KilnWarden;
            dead_kind = e.kind;
            let prev_hp = e.hp;
            e.hp -= dmg;
            e.hurt_flash = 6;
            if is_boss && prev_hp > e.max_hp / 2 && e.hp <= e.max_hp / 2 && e.hp > 0 {
                entered_p2 = true;
            }
            if is_boss {
                if entered_p2 || (e.stagger == 0 && dmg >= 4) {
                    e.stagger = 20;
                }
            } else {
                e.stagger = 10;
            }
            if e.hp <= 0 {
                e.alive = false;
                killed = true;
            }
        }
        if entered_p2 {
            self.world.fx.shake = 9;
            self.world.fx.hitstop = 6;
            self.world.fx.shockwaves.push((ex, ey - 16.0, 26, 0xFF6B2B));
            self.spawn_burst(ex, ey - 16.0, 0xFF8838, 22);
            self.world.fx.dmg_pops.push(DamagePop {
                x: ex,
                y: ey - 40.0,
                text: "PHASE II".to_string(),
                color: 0xFF9F43,
                life: 44,
            });
            self.audio.trigger(Sfx::Deflect);
        }
        self.world.fx.dmg_pops.push(DamagePop {
            x: ex,
            y: ey - 18.0,
            text: format!("{dmg}"),
            color: if dmg >= 3 { 0xFFD23F } else { 0x9DEFFF },
            life: 24,
        });
        if killed {
            self.world.fx.shake = if is_boss { 10 } else { 4 };
            self.world.fx.hitstop = if is_boss { 7 } else { 3 };
            self.world.fx.shockwaves.push((
                ex,
                ey,
                if is_boss { 20 } else { 12 },
                if is_boss { 0xFFF2A6 } else { 0x7CF3FF },
            ));
            self.spawn_burst(ex, ey, 0x7CF3FF, if is_boss { 28 } else { 12 });
            self.audio.trigger(Sfx::Kill);
            let base_gold = match dead_kind {
                EnemyKind::AshHusk | EnemyKind::CenserWisp => 2,
                EnemyKind::ShieldAcolyte => 4,
                EnemyKind::KilnBrute => 6,
                EnemyKind::KilnWarden => 10,
            };
            let drops = if self.world.progress.stats.double_gold {
                base_gold * 2
            } else {
                base_gold
            };
            for k in 0..drops {
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Coin,
                    x: ex,
                    y: ey,
                    vx: (k as f32 - (drops as f32 * 0.5)) * 0.7,
                    vy: -2.6,
                    life: 540,
                });
            }
            if !is_boss
                && self.world.player.hp < self.world.progress.stats.max_hp
                && (dead_kind == EnemyKind::KilnBrute
                    || (self.world.tick + self.world.progress.gold) % 4 == 0)
            {
                self.world.pickups.push(Pickup {
                    kind: PickupKind::Heart,
                    x: ex,
                    y: ey - 4.0,
                    vx: 0.0,
                    vy: -3.2,
                    life: 540,
                });
            }
        } else {
            self.spawn_burst(ex, ey, 0xFFFFFF, 7);
            self.audio.trigger(Sfx::Hurt);
        }
    }

    pub(super) fn update_projectiles(&mut self) {
        let mut keep = Vec::with_capacity(self.world.projectiles.len());
        let mut hurt = false;
        let mut hits = Vec::new();
        let px = self.world.player.px;
        let py = self.world.player.py - 12.0;
        let sliding = self.world.player.slide_timer > 0;
        let mirror = self.world.progress.stats.mirror_parry;
        for mut pr in std::mem::take(&mut self.world.projectiles) {
            if pr.life == 0 {
                continue;
            }
            pr.life -= 1;
            pr.x += pr.vx;
            pr.y += pr.vy;
            if self.tile_at((pr.x / 16.0).floor() as i32, (pr.y / 16.0).floor() as i32)
                == RoomTile::Solid
            {
                continue;
            }
            if pr.friendly {
                let mut hit = false;
                for (ei, e) in self.world.enemies.iter().enumerate() {
                    if !e.alive {
                        continue;
                    }
                    let eh = match e.kind {
                        EnemyKind::KilnWarden => 38.0,
                        EnemyKind::KilnBrute => 28.0,
                        EnemyKind::ShieldAcolyte => 24.0,
                        EnemyKind::AshHusk => 13.0,
                        EnemyKind::CenserWisp => 16.0,
                    };
                    let ey_mid = if e.kind == EnemyKind::CenserWisp {
                        e.y
                    } else {
                        e.y - eh * 0.5
                    };
                    if (pr.x - e.x).abs() < 18.0 && (pr.y - ey_mid).abs() < eh * 0.5 + 10.0 {
                        hits.push((ei, pr.damage, e.x, ey_mid));
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    keep.push(pr);
                }
            } else if (pr.x - px).abs() < HALF_W + 4.0 && (pr.y - py).abs() < 14.0 {
                if sliding {
                    pr.friendly = true;
                    pr.vx = -pr.vx * 1.75;
                    pr.vy = -pr.vy * 1.75;
                    pr.damage = if mirror { 4 } else { 2 };
                    pr.color = if mirror { 0xE2C8FF } else { 0x7CF3FF };
                    if mirror {
                        self.world.player.soul_hp = (self.world.player.soul_hp + 1).min(6);
                    }
                    self.world.player.shade_glint = 12;
                    self.audio.trigger(Sfx::Deflect);
                    self.spawn_burst(pr.x, pr.y, 0x9DEFFF, 6);
                    keep.push(pr);
                } else {
                    hurt = true;
                }
            } else {
                keep.push(pr);
            }
        }
        self.world.projectiles = keep;
        for (ei, dmg, ex, ey) in hits {
            self.damage_enemy(ei, dmg, ex, ey);
        }
        if hurt {
            self.hurt_player_dmg(1);
        }
    }

    pub(super) fn update_pickups(&mut self) {
        let px = self.world.player.px;
        let py = self.world.player.py - 12.0;
        let max_y = self.world.rooms[self.world.cur_room].h as f32 * 16.0;
        let mut gold = 0;
        let mut healed = 0;
        let mut keep = Vec::with_capacity(self.world.pickups.len());
        for mut pk in std::mem::take(&mut self.world.pickups) {
            if pk.life == 0 {
                continue;
            }
            pk.life -= 1;
            let dx = px - pk.x;
            let dy = py - pk.y;
            let d = (dx * dx + dy * dy).sqrt();
            // Let freshly popped coins arc visibly out of boxes/enemies for ~0.33s before magnetizing!
            let can_collect = pk.life <= 520;
            if can_collect && d < 58.0 && d > 1.0 {
                pk.vx += (dx / d) * 0.48;
                pk.vy += (dy / d) * 0.48;
            } else {
                pk.vy = (pk.vy + 0.28).min(5.2);
                pk.vx *= 0.96;
            }
            // Horizontal solid-wall collision so coins never embed into masonry
            let cur_ty = ((pk.y - 2.0) / 16.0).floor() as i32;
            let next_x = pk.x + pk.vx;
            let next_tx = (next_x / 16.0).floor() as i32;
            if self.tile_at(next_tx, cur_ty) == RoomTile::Solid {
                pk.vx = -pk.vx * 0.5;
            } else {
                pk.x = next_x;
            }
            // Vertical landing on solid floors & one-way platforms strictly from above
            let prev_y = pk.y;
            pk.y += pk.vy;
            if pk.vy >= 0.0 {
                let tx = (pk.x / 16.0).floor() as i32;
                let ty = (pk.y / 16.0).floor() as i32;
                let t = self.tile_at(tx, ty);
                let from_above = prev_y <= ty as f32 * 16.0 + 4.0;
                if from_above && (t == RoomTile::Solid || t == RoomTile::Platform) {
                    pk.y = ty as f32 * 16.0;
                    if pk.vy.abs() > 1.2 {
                        pk.vy = -pk.vy * 0.45;
                    } else {
                        pk.vy = 0.0;
                    }
                }
            }
            if pk.y > max_y {
                continue;
            }
            if can_collect && (pk.x - px).abs() < 14.0 && (pk.y - py).abs() < 18.0 {
                match pk.kind {
                    PickupKind::Coin => gold += 1,
                    PickupKind::Heart => healed += 1,
                }
            } else {
                keep.push(pk);
            }
        }
        self.world.pickups = keep;
        if gold > 0 {
            self.world.progress.gold += gold;
            self.audio.trigger(Sfx::Pickup);
        }
        if healed > 0 {
            self.world.player.hp = (self.world.player.hp + healed).min(self.world.progress.stats.max_hp);
            self.audio.trigger(Sfx::ItemGet);
            self.spawn_burst(px, py, 0xFF5A8A, 8);
        }
    }

    pub(super) fn hurt_player_dmg(&mut self, dmg: i32) {
        if self.world.player.hurt_timer > 0 || self.world.mode != Mode::Playing {
            return;
        }
        self.world.player.hurt_timer = 48;
        self.world.player.clinging_wall = 0;
        self.world.player.vy = -3.8;
        self.world.player.hold_charge = 0;
        self.world.player.aiming = false;
        self.world.player.skating = false;
        self.world.fx.shake = 6;
        if self.world.player.soul_hp > 0 {
            self.world.player.soul_hp -= 1;
            self.audio.trigger(Sfx::Deflect);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x5CEBFF, 10);
            return;
        }
        self.world.player.hp -= dmg;
        if self.world.player.hp <= 0 {
            self.world.player.hp = 0;
            self.world.player.vx = 0.0;
            self.world.player.vy = 0.0;
            self.world.player.slide_timer = 0;
            self.world.progress.deaths = self.world.progress.deaths.saturating_add(1);
            self.sync_save();
            self.world.mode = Mode::Dead;
            self.audio.trigger(Sfx::Death);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0x7CF3FF, 24);
        } else {
            self.audio.trigger(Sfx::Hurt);
            self.spawn_burst(self.world.player.px, self.world.player.py - 12.0, 0xFF7B7B, 8);
        }
    }

}
