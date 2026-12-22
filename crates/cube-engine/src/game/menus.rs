//! Menu state machine, dialogue typewriter, and mouse hover/scroll/click handlers.

use crate::audio::Sfx;
use crate::types::{InputDevice, Mode, Speaker};
use super::CubeGame;


pub(super) struct MenuFrameInput {
    pub up_edge: bool,
    pub down_edge: bool,
    pub jump_edge: bool,
    pub slide_edge: bool,
    pub pause_edge: bool,
    pub map_edge: bool,
    pub cancel_edge: bool,
    pub escape_edge: bool,
    pub m_confirm: bool,
    pub m_cancel: bool,
    pub menu_ok: bool,
    pub menu_back: bool,
    pub biome: u32,
}

impl CubeGame {
    pub fn mouse_scroll(&mut self, dy: i8) {
        if dy != 0 {
            self.world.input.input_device = InputDevice::KeyboardMouse;
            self.world.menu.pending_wheel = if dy < 0 { -1 } else { 1 };
        }
    }

    /// Hover menu items at `480×270` logical canvas coordinates.
    pub fn mouse_menu_move(&mut self, sx: f32, sy: f32) {
        match self.world.mode {
            Mode::Title if !self.world.menu.show_controls => {
                if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                    for i in 0..item_count {
                        let y = 142.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.menu.title_cursor != i {
                                self.world.menu.title_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.menu.overwrite_cursor != i {
                                self.world.menu.overwrite_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu if !self.world.menu.show_controls => {
                if (134.0..=346.0).contains(&sx) {
                    for i in 0..7u8 {
                        let y = 88.0 + i as f32 * 17.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            if self.world.menu.pause_cursor != i {
                                self.world.menu.pause_cursor = i;
                                self.audio.trigger(Sfx::UiMove);
                            }
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Click menu items at `480×270` logical coordinates (`right_click` acts as Back/Cancel).
    pub fn mouse_menu_click(&mut self, sx: f32, sy: f32, right_click: bool) {
        self.world.input.input_device = InputDevice::KeyboardMouse;
        if right_click {
            self.world.menu.pending_menu_cancel = true;
            return;
        }
        match self.world.mode {
            Mode::Title => {
                if self.world.menu.show_controls {
                    self.world.menu.pending_menu_cancel = true;
                } else if (42.0..=182.0).contains(&sx) {
                    let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                    for i in 0..item_count {
                        let y = 142.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.menu.title_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::ConfirmOverwrite => {
                if (128.0..=352.0).contains(&sx) {
                    for i in 0..2u8 {
                        let y = 128.0 + i as f32 * 18.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.menu.overwrite_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::PauseMenu => {
                if self.world.menu.show_controls {
                    self.world.menu.pending_menu_cancel = true;
                } else if (134.0..=346.0).contains(&sx) {
                    for i in 0..7u8 {
                        let y = 88.0 + i as f32 * 17.0;
                        if sy >= y - 4.0 && sy <= y + 12.0 {
                            self.world.menu.pause_cursor = i;
                            self.world.menu.pending_menu_confirm = true;
                            break;
                        }
                    }
                }
            }
            Mode::StatsView | Mode::Paused | Mode::Dead | Mode::Won | Mode::DashTutorial => {
                self.world.menu.pending_menu_confirm = true;
            }
            Mode::Playing => {}
        }
    }


    pub(super) fn step_active_dialogue(
        &mut self,
        jump_edge: bool,
        pause_edge: bool,
        slide_edge: bool,
        in_boss: bool,
        biome: u32,
    ) -> Option<Vec<i16>> {
        if let Some(ref mut dlg) = self.world.dialogue {
            self.world.tick = self.world.tick.wrapping_add(1);
            let cur_speaker = dlg.current_speaker();
            let is_stele_page = cur_speaker == Speaker::Tablet && dlg.page_idx == 0;
            let full_len = dlg.current_text().chars().count();
            if dlg.char_idx < full_len {
                dlg.char_tick += 1;
                if dlg.char_tick >= 2 {
                    dlg.char_tick = 0;
                    if let Some(ch) = dlg.current_text().chars().nth(dlg.char_idx) {
                        if cur_speaker == Speaker::Cube && ch == '?' {
                            self.audio.trigger_voice(true);
                        } else if !is_stele_page && ch.is_alphanumeric() && dlg.char_idx % 2 == 0 {
                            self.audio.trigger_voice(false);
                        }
                    }
                    dlg.char_idx += 1;
                }
            }
            if jump_edge || pause_edge || slide_edge {
                if !dlg.is_page_done() {
                    dlg.char_idx = full_len;
                    self.audio.trigger(Sfx::UiMove);
                } else if dlg.page_idx + 1 < dlg.pages.len() {
                    dlg.page_idx += 1;
                    dlg.char_idx = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                } else {
                    self.world.dialogue = None;
                    self.audio.trigger(Sfx::UiConfirm);
                }
            }
            return Some(self.audio.step_frame_stereo_floor(true, in_boss, biome));
        }
        None
    }

    pub(super) fn step_menu_mode(&mut self, inp: MenuFrameInput) -> Option<Vec<i16>> {
        let MenuFrameInput {
            up_edge,
            down_edge,
            jump_edge,
            slide_edge,
            pause_edge,
            map_edge,
            cancel_edge,
            escape_edge,
            m_confirm,
            m_cancel,
            menu_ok,
            menu_back,
            biome,
        } = inp;
        match self.world.mode {
            Mode::Title => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    if jump_edge
                        || slide_edge
                        || cancel_edge
                        || escape_edge
                        || pause_edge
                        || map_edge
                        || up_edge
                        || down_edge
                        || m_confirm
                        || m_cancel
                    {
                        self.world.menu.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return Some(self.audio.step_frame_stereo_floor(true, false, 1));
                }
                let item_count = if self.meta.has_save { 4u8 } else { 3u8 };
                if self.world.menu.title_cursor >= item_count {
                    self.world.menu.title_cursor = 0;
                }
                if up_edge {
                    self.world.menu.title_cursor =
                        (self.world.menu.title_cursor + item_count - 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.title_cursor = (self.world.menu.title_cursor + 1) % item_count;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok && self.world.fx.fade_dir == 0 {
                    let choice = if self.meta.has_save {
                        self.world.menu.title_cursor
                    } else {
                        self.world.menu.title_cursor + 1
                    };
                    match choice {
                        0 => {
                            self.world.menu.pending_continue = true;
                            self.world.fx.fade_dir = 1;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        1 => {
                            if self.meta.has_save {
                                self.world.mode = Mode::ConfirmOverwrite;
                                self.world.menu.overwrite_cursor = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            } else {
                                self.world.menu.pending_start_new = true;
                                self.world.fx.fade_dir = 1;
                                self.audio.trigger(Sfx::UiConfirm);
                            }
                        }
                        2 => {
                            self.world.menu.show_controls = true;
                            self.audio.trigger(Sfx::UiConfirm);
                        }
                        _ => {
                            self.should_quit = true;
                            self.audio.trigger(Sfx::UiCancel);
                        }
                    }
                }
                return Some(self.audio.step_frame_stereo_floor(true, false, 1));
            }
            Mode::DashTutorial => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.world.menu.tutorial_tick = self.world.menu.tutorial_tick.saturating_add(1);
                if (jump_edge || slide_edge || pause_edge || m_confirm) && self.world.menu.tutorial_tick > 18 {
                    self.world.mode = Mode::Playing;
                    self.world.progress.biomes_discovered = 1;
                    self.world.fx.biome_card = Some((1, 165));
                    self.world.fx.fade_alpha = 220;
                    self.world.fx.fade_dir = -1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if self.world.menu.tutorial_tick >= 540 {
                    self.world.menu.tutorial_tick = 0; // loop smoothly until player skips/begins
                }
                return Some(self.audio.step_frame_stereo_floor(true, false, 1));
            }
            Mode::ConfirmOverwrite => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if up_edge || down_edge {
                    self.world.menu.overwrite_cursor ^= 1;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_back {
                    self.world.mode = Mode::Title;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_ok {
                    if self.world.menu.overwrite_cursor == 0 {
                        self.world.menu.pending_start_new = true;
                        self.world.fx.fade_dir = 1;
                        self.audio.trigger(Sfx::UiConfirm);
                    } else {
                        self.world.mode = Mode::Title;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                }
                return Some(self.audio.step_frame_stereo_floor(true, false, 1));
            }
            Mode::PauseMenu => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if self.world.menu.show_controls {
                    if menu_back || menu_ok {
                        self.world.menu.show_controls = false;
                        self.audio.trigger(Sfx::UiCancel);
                    }
                    return Some(self.audio.step_frame_stereo_floor(false, false, biome));
                }
                const N: u8 = 7;
                if menu_back {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if up_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + N - 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if down_edge {
                    self.world.menu.pause_cursor = (self.world.menu.pause_cursor + 1) % N;
                    self.audio.trigger(Sfx::UiMove);
                } else if menu_ok {
                    self.audio.trigger(Sfx::UiConfirm);
                    match self.world.menu.pause_cursor {
                        0 => self.world.mode = Mode::Playing,
                        1 => self.world.mode = Mode::Paused,
                        2 => self.world.mode = Mode::StatsView,
                        3 => self.world.menu.show_controls = true,
                        4 => self.audio.music_enabled = !self.audio.music_enabled,
                        5 => {
                            let sh = self.world.progress.shrine_room;
                            let (sx, sy) = Self::shrine_spawn_in(&self.world.rooms, sh);
                            self.world.mode = Mode::Playing;
                            self.world.player.hp = self.world.progress.stats.max_hp;
                            self.world.player.soul_hp = self
                                .world
                                .player
                                .soul_hp
                                .max(self.world.progress.stats.base_armor)
                                .min(6);
                            self.world.player.vx = 0.0;
                            self.world.player.vy = 0.0;
                            self.world.player.slide_timer = 0;
                            self.world.player.clinging_wall = 0;
                            self.reset_regular_enemies_on_rest();
                            self.sync_save();
                            self.enter_room(sh, sx, sy, None);
                        }
                        _ => {
                            if self.meta.has_save {
                                self.sync_save();
                            }
                            self.world.mode = Mode::Title;
                            self.world.menu.title_cursor = 0;
                        }
                    }
                }
                return Some(self.audio.step_frame_stereo_floor(false, false, biome));
            }
            Mode::StatsView => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                } else if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return Some(self.audio.step_frame_stereo_floor(false, false, biome));
            }
            Mode::Paused => {
                self.world.tick = self.world.tick.wrapping_add(1);
                if map_edge {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiCancel);
                } else if menu_back || menu_ok {
                    self.world.mode = Mode::PauseMenu;
                    self.audio.trigger(Sfx::UiCancel);
                }
                return Some(self.audio.step_frame_stereo_floor(false, false, biome));
            }
            Mode::Dead => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if menu_ok {
                    let sh = self.world.progress.shrine_room;
                    let (sx, sy) = Self::shrine_spawn_in(&self.world.rooms, sh);
                    self.world.mode = Mode::Playing;
                    self.world.player.hp = self.world.progress.stats.max_hp;
                    self.world.player.soul_hp = self.world.progress.stats.base_armor.min(6);
                    self.world.player.hurt_timer = 45;
                    self.world.fx.fade_alpha = 220;
                    self.world.fx.fade_dir = -1;
                    self.reset_regular_enemies_on_rest();
                    self.enter_room(sh, sx, sy, None);
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return Some(self.audio.step_frame_stereo_floor(false, false, biome));
            }
            Mode::Won => {
                self.world.tick = self.world.tick.wrapping_add(1);
                self.update_particles();
                if up_edge {
                    self.world.menu.pending_start_new = true;
                    self.world.fx.fade_dir = 1;
                    self.audio.trigger(Sfx::UiConfirm);
                } else if menu_ok {
                    self.world.mode = Mode::Playing;
                    self.audio.trigger(Sfx::UiConfirm);
                }
                return Some(self.audio.step_frame_stereo_floor(false, false, biome));
            }
            Mode::Playing => {
                if pause_edge || escape_edge {
                    self.world.mode = Mode::PauseMenu;
                    self.world.menu.pause_cursor = 0;
                    self.audio.trigger(Sfx::UiConfirm);
                    return Some(self.audio.step_frame_stereo_floor(false, false, biome));
                }
                if map_edge {
                    self.world.mode = Mode::Paused;
                    self.audio.trigger(Sfx::UiConfirm);
                    return Some(self.audio.step_frame_stereo_floor(false, false, biome));
                }
            }
        }
        None
    }
}
