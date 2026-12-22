//! Clean modern gamepad input handling for THE CUBE via `gilrs` + native PS5 DualSense HID.

use crate::dualsense::DualSenseReader;
use cube_engine::btn;
use gilrs::{Axis, Button, Event, EventType, Gilrs};

const STICK_DEADZONE: f32 = 0.35;

#[derive(Default)]
pub struct GamepadActions {
    pub buttons: u16,
    pub slide_held: bool,
    pub spikes_held: bool,
    pub aim_x: f32,
    pub aim_y: f32,
    pub active: bool,
    pub is_playstation: bool,
}

fn is_playstation_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l.contains("playstation")
        || l.contains("dualsense")
        || l.contains("dualshock")
        || l.contains("sony")
        || l.contains("ps4")
        || l.contains("ps5")
        || l.contains("wireless controller")
}

pub struct GamepadManager {
    gilrs: Option<Gilrs>,
    dualsense: DualSenseReader,
}

impl GamepadManager {
    pub fn new() -> Self {
        let dualsense = DualSenseReader::new();
        let mut gilrs = match Gilrs::new() {
            Ok(g) => Some(g),
            Err(e) => {
                eprintln!("Gamepad warning: failed to initialize gilrs: {e}");
                None
            }
        };

        if let Some(ref mut g) = gilrs {
            let mut any = false;
            for (_id, gp) in g.gamepads() {
                println!("Gamepad connected: {} ({:?})", gp.name(), gp.power_info());
                any = true;
            }
            if !any {
                println!("Gamepad: none detected yet (hot-plug supported).");
            }
        }

        Self { gilrs, dualsense }
    }

    pub fn poll(&mut self) -> GamepadActions {
        let ds = self.dualsense.poll();
        let mut out = GamepadActions::default();
        if let Some(ref mut g) = self.gilrs {
            while let Some(Event { id, event, .. }) = g.next_event() {
                match event {
                    EventType::Connected => println!("Gamepad connected: {}", g.gamepad(id).name()),
                    EventType::Disconnected => println!("Gamepad disconnected (id {id})"),
                    _ => {}
                }
            }

            for (_id, gp) in g.gamepads() {
                if !gp.is_connected() {
                    continue;
                }
                let lx = gp.value(Axis::LeftStickX);
                let ly = gp.value(Axis::LeftStickY);
                let dx = gp.value(Axis::DPadX);
                let dy = gp.value(Axis::DPadY);

                let mut gp_used = false;
                let mut gp_aim_x = 0.0f32;
                let mut gp_aim_y = 0.0f32;
                let mut gp_btns = 0u16;
                let mut gp_slide = false;
                let mut gp_spikes = false;

                if gp.is_pressed(Button::DPadUp) || ly > STICK_DEADZONE || dy > STICK_DEADZONE {
                    gp_btns |= btn::UP;
                }
                if gp.is_pressed(Button::DPadDown) || ly < -STICK_DEADZONE || dy < -STICK_DEADZONE {
                    gp_btns |= btn::DOWN;
                }
                if gp.is_pressed(Button::DPadLeft) || lx < -STICK_DEADZONE || dx < -STICK_DEADZONE {
                    gp_btns |= btn::LEFT;
                }
                if gp.is_pressed(Button::DPadRight) || lx > STICK_DEADZONE || dx > STICK_DEADZONE {
                    gp_btns |= btn::RIGHT;
                }
                if (lx * lx + ly * ly).sqrt() > 0.22 {
                    gp_aim_x = lx;
                    gp_aim_y = -ly;
                    gp_used = true;
                }

                if gp.is_pressed(Button::South) {
                    gp_btns |= btn::JUMP;
                }
                if gp.is_pressed(Button::West) {
                    gp_btns |= btn::SLICK;
                }
                if gp.is_pressed(Button::East) {
                    gp_btns |= btn::CANCEL | btn::SLIDE;
                    gp_slide = true;
                }
                if gp.is_pressed(Button::RightTrigger) || gp.is_pressed(Button::RightTrigger2) {
                    gp_btns |= btn::SLIDE;
                    gp_slide = true;
                }
                if gp.is_pressed(Button::North)
                    || gp.is_pressed(Button::LeftTrigger)
                    || gp.is_pressed(Button::LeftTrigger2)
                {
                    gp_spikes = true;
                }
                if gp.is_pressed(Button::Start) {
                    gp_btns |= btn::PAUSE;
                }
                if gp.is_pressed(Button::Select) {
                    gp_btns |= btn::MAP;
                }

                if gp_btns != 0 || gp_slide || gp_spikes {
                    gp_used = true;
                }
                out.buttons |= gp_btns;
                out.slide_held |= gp_slide;
                out.spikes_held |= gp_spikes;
                if gp_aim_x != 0.0 || gp_aim_y != 0.0 {
                    out.aim_x = gp_aim_x;
                    out.aim_y = gp_aim_y;
                }
                if gp_used {
                    out.active = true;
                    if is_playstation_name(gp.name()) {
                        out.is_playstation = true;
                    }
                }
            }
        }

        let ds_active = ds.buttons != 0
            || ds.slide_held
            || ds.spikes_held
            || (ds.aim_x * ds.aim_x + ds.aim_y * ds.aim_y) > 0.048;
        if ds_active {
            // Avoid double-polling gilrs + raw HID when native DualSense is active!
            return GamepadActions {
                buttons: ds.buttons,
                slide_held: ds.slide_held,
                spikes_held: ds.spikes_held,
                aim_x: if (ds.aim_x * ds.aim_x + ds.aim_y * ds.aim_y) > 0.048 {
                    ds.aim_x
                } else {
                    0.0
                },
                aim_y: if (ds.aim_x * ds.aim_x + ds.aim_y * ds.aim_y) > 0.048 {
                    ds.aim_y
                } else {
                    0.0
                },
                active: true,
                is_playstation: true,
            };
        }
        out
    }
}
