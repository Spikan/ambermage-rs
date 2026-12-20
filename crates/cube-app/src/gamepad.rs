//! Clean modern gamepad input handling for THE CUBE via `gilrs` + native PS5 DualSense HID.

use crate::dualsense::DualSenseReader;
use cube_engine::btn;
use gilrs::{Axis, Button, Event, EventType, Gilrs};

const STICK_DEADZONE: f32 = 0.35;

#[derive(Default)]
pub struct GamepadActions {
    pub buttons: u8,
    pub slide_held: bool,
    pub spikes_held: bool,
    pub aim_x: f32,
    pub aim_y: f32,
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

                if gp.is_pressed(Button::DPadUp) || ly > STICK_DEADZONE || dy > STICK_DEADZONE {
                    out.buttons |= btn::UP;
                }
                if gp.is_pressed(Button::DPadDown) || ly < -STICK_DEADZONE || dy < -STICK_DEADZONE {
                    out.buttons |= btn::DOWN;
                }
                if gp.is_pressed(Button::DPadLeft) || lx < -STICK_DEADZONE || dx < -STICK_DEADZONE {
                    out.buttons |= btn::LEFT;
                }
                if gp.is_pressed(Button::DPadRight) || lx > STICK_DEADZONE || dx > STICK_DEADZONE {
                    out.buttons |= btn::RIGHT;
                }
                if (lx * lx + ly * ly).sqrt() > 0.22 {
                    out.aim_x = lx;
                    out.aim_y = -ly;
                }

                if gp.is_pressed(Button::South) || gp.is_pressed(Button::East) {
                    out.buttons |= btn::JUMP;
                }
                if gp.is_pressed(Button::West) || gp.is_pressed(Button::RightTrigger) {
                    out.buttons |= btn::SLIDE;
                    out.slide_held = true;
                }
                if gp.is_pressed(Button::North)
                    || gp.is_pressed(Button::LeftTrigger)
                    || gp.is_pressed(Button::LeftTrigger2)
                {
                    out.spikes_held = true;
                }
                if gp.is_pressed(Button::Start) {
                    out.buttons |= btn::PAUSE;
                }
                if gp.is_pressed(Button::Select) {
                    out.buttons |= btn::MAP;
                }
            }
        }

        out.buttons |= ds.buttons;
        out.slide_held |= ds.slide_held;
        out.spikes_held |= ds.spikes_held;
        if (ds.aim_x * ds.aim_x + ds.aim_y * ds.aim_y) > 0.048 {
            out.aim_x = ds.aim_x;
            out.aim_y = ds.aim_y;
        }
        out
    }
}
