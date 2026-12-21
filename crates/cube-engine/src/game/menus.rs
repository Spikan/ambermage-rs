//! Menu mouse hover, scroll, and click handlers.

use crate::audio::Sfx;
use crate::types::{InputDevice, Mode};
use super::CubeGame;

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

}
