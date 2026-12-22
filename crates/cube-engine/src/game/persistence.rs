//! Save persistence (`cube3;` / legacy `cube2`), LDtk hot-reload, and world initialization.

use crate::items::Stats;
use crate::ldtk::apply_ldtk_overrides;
use crate::save::MetaSave;
use crate::types::{
    FxState, InputDevice, InputTracker, MenuState, Mode, PlayerState, ProgressState, SpikeFace,
    WorldState,
};
use crate::world::build_world;
use super::CubeGame;

impl CubeGame {
    /// Hot-reload Act I room tiles & entities from an LDtk 1.5.3 JSON string.
    pub fn load_ldtk_json(&mut self, json: &str) -> Result<usize, String> {
        let n = apply_ldtk_overrides(&mut self.world.rooms, json)?;
        let broken_mask = self.world.progress.broken_crystals_mask;
        for r in &mut self.world.rooms {
            for b in &mut r.barriers {
                if b.id < 32 && (broken_mask & (1u32 << b.id)) != 0 {
                    b.broken = true;
                }
            }
        }
        let cur = self.world.cur_room;
        let (px, py) = (self.world.player.px, self.world.player.py);
        self.enter_room(cur, px, py, None);
        Ok(n)
    }

    /// Update mouse cursor position in `480×270` logical canvas coordinates.

    pub fn load_meta(&mut self, encoded: &str) {
        self.meta = MetaSave::decode(encoded);
    }

    pub fn export_meta(&self) -> String {
        self.meta.encode()
    }

    /// Flush live progress into `MetaSave` before closing the app or web tab.
    pub fn flush_save(&mut self) {
        if self.meta.has_save
            && !matches!(
                self.world.mode,
                Mode::Title | Mode::ConfirmOverwrite | Mode::DashTutorial
            )
        {
            self.sync_save();
        }
    }

    pub fn take_meta_dirty(&mut self) -> bool {
        let d = self.meta_dirty;
        self.meta_dirty = false;
        d
    }

    pub fn restart(&mut self, _seed: u64, start_playing: bool) {
        self.world = Self::init_world(if start_playing {
            Mode::Playing
        } else {
            Mode::Title
        });
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(0, 68.0, 144.0, None);
        if start_playing {
            self.world.fx.fade_alpha = 256;
            self.world.fx.fade_dir = -1;
            self.world.progress.biomes_discovered = 1;
            self.world.fx.biome_card = Some((1, 165));
            self.world.fx.room_toast = 0;
        }
    }

    pub fn continue_from_save(&mut self) {
        if !self.meta.has_save {
            self.restart(0, true);
            return;
        }
        let mut w = Self::init_world(Mode::Playing);
        w.progress.shrine_room = (self.meta.shrine_room as usize).min(w.rooms.len().saturating_sub(1));
        w.progress.shop_bought = self.meta.shop_bought;
        w.progress.gates_open = self.meta.gates_open;
        w.progress.broken_crystals_mask = self.meta.broken_crystals_mask;
        w.progress.spikes_unlocked = self.meta.spikes_unlocked;
        w.progress.powers.clear();
        for flag in &self.meta.named_flags {
            if let Some(p) = flag.strip_prefix("power:") {
                w.progress.powers.insert(p.to_string());
            }
        }
        if w.progress.spikes_unlocked {
            w.progress.powers.insert("frost_spikes".to_string());
        } else if w.progress.powers.contains("frost_spikes") {
            w.progress.spikes_unlocked = true;
        }
        w.progress.bosses_defeated = self.meta.bosses_defeated;
        w.progress.gold = self.meta.gold;
        w.progress.deaths = self.meta.deaths;
        w.run_ticks = self.meta.run_ticks;
        w.progress.biomes_discovered = self.meta.biomes_discovered;
        w.progress.seen_flags = self.meta.seen_flags;
        w.progress.ashton_seen = self.meta.ashton_seen;
        w.progress.items = self.meta.items_vec();
        w.progress.stats = Stats::from_items(&w.progress.items);
        w.player.hp = w.progress.stats.max_hp;
        w.player.soul_hp = w.progress.stats.base_armor.min(6);
        for (i, r) in w.rooms.iter_mut().enumerate() {
            r.visited = (self.meta.visited_mask & (1u32 << i)) != 0 || i == 0;
            for b in &mut r.barriers {
                if (w.progress.broken_crystals_mask & (1u32 << b.id)) != 0 {
                    b.broken = true;
                }
            }
            for p in &mut r.pedestals {
                if let Some(sb) = p.shop_bit {
                    if (w.progress.shop_bought & (1u8 << sb)) != 0 {
                        p.taken = true;
                    }
                } else if p.price == 0 && (self.meta.taken_rooms_mask & (1u32 << i)) != 0 {
                    p.taken = true;
                }
            }
            if let Some(bid) = r.boss_id {
                if (w.progress.bosses_defeated & (1u8 << bid)) != 0 {
                    r.cleared = true;
                }
            }
        }
        let spawn_room = w.progress.shrine_room;
        let (sx, sy) = Self::shrine_spawn_in(&w.rooms, spawn_room);
        self.world = w;
        self.world.fx.fade_alpha = 256;
        self.world.fx.fade_dir = -1;
        self.transition = None;
        self.audio.reset_music();
        self.enter_room(spawn_room, sx, sy, None);
    }

    pub(super) fn shrine_spawn_in(rooms: &[crate::world::WorldRoom], room_idx: usize) -> (f32, f32) {
        rooms[room_idx].shrine.unwrap_or((68.0, 144.0))
    }

    pub fn has_power(&self, id: &str) -> bool {
        self.world.progress.powers.contains(id)
            || (id == "frost_spikes" && self.world.progress.spikes_unlocked)
    }

    pub fn unlock_power(&mut self, id: &str) -> bool {
        let fresh = self.world.progress.powers.insert(id.to_string());
        if id == "frost_spikes" {
            self.world.progress.spikes_unlocked = true;
        }
        self.meta.named_flags.insert(format!("power:{id}"));
        self.meta_dirty = true;
        fresh
    }

    pub(crate) fn max_air_launches(&self) -> u8 {
        if self.has_power("double_launch") { 2 } else { 1 }
    }

    pub(crate) fn sync_save(&mut self) {
        self.meta.has_save = true;
        self.meta.shrine_room = self.world.progress.shrine_room as u32;
        self.meta.shop_bought = self.world.progress.shop_bought;
        self.meta.gates_open = self.world.progress.gates_open;
        self.meta.broken_crystals_mask = self.world.progress.broken_crystals_mask;
        self.meta.spikes_unlocked = self.world.progress.spikes_unlocked;
        self.meta.named_flags.retain(|f| !f.starts_with("power:"));
        for p in &self.world.progress.powers {
            self.meta.named_flags.insert(format!("power:{p}"));
        }
        if self.world.progress.spikes_unlocked {
            self.meta.named_flags.insert("power:frost_spikes".to_string());
        }
        self.meta.bosses_defeated = self.world.progress.bosses_defeated;
        self.meta.gold = self.world.progress.gold;
        self.meta.deaths = self.world.progress.deaths;
        self.meta.run_ticks = self.world.run_ticks;
        self.meta.biomes_discovered = self.world.progress.biomes_discovered;
        self.meta.seen_flags = self.world.progress.seen_flags;
        self.meta.ashton_seen = self.world.progress.ashton_seen;
        let mut vis = 0u32;
        let mut taken = 0u32;
        for (i, r) in self.world.rooms.iter().enumerate() {
            if r.visited {
                vis |= 1u32 << i;
            }
            let free_peds: Vec<_> = r.pedestals.iter().filter(|p| p.price == 0).collect();
            if !free_peds.is_empty() && free_peds.iter().all(|p| p.taken) {
                taken |= 1u32 << i;
            }
        }
        self.meta.visited_mask = vis;
        self.meta.taken_rooms_mask = taken;
        self.meta.items_mask = 0;
        for &it in &self.world.progress.items {
            self.meta.mark_item(it);
        }
        self.meta_dirty = true;
    }

    pub(super) fn init_world(mode: Mode) -> WorldState {
        let rooms = build_world();
        let stats = Stats::from_items(&[]);
        WorldState {
            mode,
            tick: 0,
            run_ticks: 0,
            rooms,
            cur_room: 0,
            cam_x: 0.0,
            cam_y: 0.0,
            dialogue: None,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            player: PlayerState {
                px: 74.0,
                py: 240.0,
                vx: 0.0,
                vy: 0.0,
                facing_right: true,
                on_ground: true,
                coyote: 0,
                jump_buf: 0,
                hurt_timer: 0,
                hp: stats.max_hp,
                soul_hp: 0,
                spikes_out: false,
                spike_face: SpikeFace::Right,
                clinging_wall: 0,
                skating: false,
                last_tap_dir: 0,
                tap_window: 0,
                skid_timer: 0,
                slide_timer: 0,
                is_heavy_launch: false,
                slide_cd: 0,
                hold_charge: 0,
                aiming: false,
                aim_dx: 1.0,
                aim_dy: 0.0,
                aim_ticks: 0,
                air_launches_left: 1,
                bell_pitch_step: 0,
                squash: 0.0,
                visual_angle: 0.0,
                spin_timer: 0,
                shade_glint: 0,
                enemy_hit_cd: 0,
                wall_hit_cd: 0,
            },
            progress: ProgressState {
                shrine_room: 0,
                shop_bought: 0,
                gates_open: 0,
                broken_crystals_mask: 0,
                spikes_unlocked: false,
                powers: std::collections::BTreeSet::new(),
                bosses_defeated: 0,
                seen_flags: 0,
                ashton_seen: 0,
                biomes_discovered: 0,
                deaths: 0,
                gold: 0,
                items: Vec::new(),
                stats,
            },
            menu: MenuState {
                title_cursor: 0,
                pause_cursor: 0,
                overwrite_cursor: 0,
                show_controls: false,
                tutorial_tick: 0,
                pending_wheel: 0,
                pending_menu_confirm: false,
                pending_menu_cancel: false,
                pending_start_new: false,
                pending_continue: false,
            },
            input: InputTracker {
                prev_a: false,
                prev_b: false,
                prev_c: false,
                prev_up: false,
                prev_down: false,
                prev_left: false,
                prev_right: false,
                prev_start: false,
                prev_map: false,
                prev_cancel: false,
                prev_escape: false,
                input_device: InputDevice::default(),
                analog_x: 0.0,
                analog_y: 0.0,
                mouse_x: 240.0,
                mouse_y: 135.0,
                mouse_visible: false,
            },
            fx: FxState {
                particles: Vec::new(),
                dmg_pops: Vec::new(),
                afterimages: Vec::new(),
                shockwaves: Vec::new(),
                banner: None,
                biome_card: None,
                room_toast: 0,
                hitstop: 0,
                shake: 0,
                fade_alpha: 0,
                fade_dir: 0,
                boss_drop_timer: 0,
                room_grace: 0,
            },
        }
    }

}
