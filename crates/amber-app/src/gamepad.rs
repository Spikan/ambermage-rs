//! Modern gamepad input handling via `gilrs` (XInput + DirectInput/HID + hot-plug).

use crate::dualsense::DualSenseReader;
use gilrs::{Axis, Button, Event, EventType, Gilrs};
use amber_engine::btn;

const STICK_DEADZONE: f32 = 0.35;

#[derive(Default)]
pub struct GamepadActions {
    pub nes_mask: u8,
    pub rapid_fire: bool,
    pub rewind: bool,
    pub weapon_prev: bool,
    pub weapon_prev_held: bool,
    pub weapon_next: bool,
    pub slide_held: bool,
    pub quick_save: bool,
    pub quick_load: bool,
    pub aim_x: f32,
    pub aim_y: f32,
}

pub struct GamepadManager {
    gilrs: Option<Gilrs>,
    dualsense: DualSenseReader,
    active_name: Option<String>,
    prev_lb: bool,
    prev_rb: bool,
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

        let mut active_name = None;
        if let Some(ref mut g) = gilrs {
            for (_id, gp) in g.gamepads() {
                println!("Gamepad connected: {} ({:?})", gp.name(), gp.power_info());
                if active_name.is_none() {
                    active_name = Some(gp.name().to_string());
                }
            }
            if active_name.is_none() {
                println!("Gamepad: none detected yet (hot-plug supported).");
            }
        }

        Self {
            gilrs,
            dualsense,
            active_name,
            prev_lb: false,
            prev_rb: false,
        }
    }

    pub fn active_name(&self) -> Option<&str> {
        if self.dualsense.is_connected() {
            return Some("PS5 DualSense");
        }
        self.active_name.as_deref()
    }

    /// Poll all connected gamepads and return merged NES buttons + edge-triggered modern actions.
    pub fn poll(&mut self) -> GamepadActions {
        let ds = self.dualsense.poll();
        let mut out = GamepadActions::default();
        if let Some(ref mut g) = self.gilrs {

        while let Some(Event { id, event, .. }) = g.next_event() {
            match event {
                EventType::Connected => {
                    let gp = g.gamepad(id);
                    println!("Gamepad connected: {}", gp.name());
                    if self.active_name.is_none() {
                        self.active_name = Some(gp.name().to_string());
                    }
                }
                EventType::Disconnected => {
                    println!("Gamepad disconnected (id {id})");
                    self.active_name = g.gamepads().next().map(|(_, gp)| gp.name().to_string());
                }
                _ => {}
            }
        }

        let mut lb_now = false;
        let mut rb_now = false;
        let mut select_held = false;

        for (_id, gp) in g.gamepads() {
            if !gp.is_connected() {
                continue;
            }
            let lx = gp.value(Axis::LeftStickX);
            let ly = gp.value(Axis::LeftStickY);
            let dx = gp.value(Axis::DPadX);
            let dy = gp.value(Axis::DPadY);

            if gp.is_pressed(Button::DPadUp) || ly > STICK_DEADZONE || dy > STICK_DEADZONE {
                out.nes_mask |= btn::UP;
            }
            if gp.is_pressed(Button::DPadDown) || ly < -STICK_DEADZONE || dy < -STICK_DEADZONE {
                out.nes_mask |= btn::DOWN;
            }
            if gp.is_pressed(Button::DPadLeft) || lx < -STICK_DEADZONE || dx < -STICK_DEADZONE {
                out.nes_mask |= btn::LEFT;
            }
            if gp.is_pressed(Button::DPadRight) || lx > STICK_DEADZONE || dx > STICK_DEADZONE {
                out.nes_mask |= btn::RIGHT;
            }
            if (lx * lx + ly * ly).sqrt() > 0.22 {
                out.aim_x = lx;
                out.aim_y = -ly; // gilrs Y+ is UP; engine screen Y+ is DOWN
            }

            // Mega Man Legacy Collection layout:
            //   South (A/Cross)  & East (B/Circle) = Jump (NES A)
            //   West (X/Square)                    = Shoot (NES B)
            //   North (Y/Triangle)                 = Rapid-Fire Buster
            if gp.is_pressed(Button::South) || gp.is_pressed(Button::East) {
                out.nes_mask |= btn::A;
            }
            if gp.is_pressed(Button::West) {
                out.nes_mask |= btn::B;
            }
            if gp.is_pressed(Button::North) {
                out.rapid_fire = true;
            }
            if gp.is_pressed(Button::Start) {
                out.nes_mask |= btn::START;
            }
            if gp.is_pressed(Button::Select) {
                out.nes_mask |= btn::SELECT;
                select_held = true;
            }
            if gp.is_pressed(Button::LeftTrigger) {
                lb_now = true;
            }
            if gp.is_pressed(Button::RightTrigger) {
                rb_now = true;
            }
            if gp.is_pressed(Button::LeftTrigger2) || gp.value(Axis::LeftZ) > 0.35 {
                out.rewind = true;
            }
        }

        let lb_edge = lb_now && !self.prev_lb;
        let rb_edge = rb_now && !self.prev_rb;
        self.prev_lb = lb_now;
        self.prev_rb = rb_now;

        if select_held {
            out.quick_load = lb_edge;
            out.quick_save = rb_edge;
        } else {
            out.weapon_prev = lb_edge;
            out.weapon_prev_held = lb_now;
            out.weapon_next = rb_edge;
            out.slide_held = rb_now;
        }
        } // end if let Some(ref mut g) = self.gilrs

        out.nes_mask |= ds.nes_mask;
        out.rapid_fire |= ds.rapid_fire;
        out.rewind |= ds.rewind;
        out.weapon_prev |= ds.weapon_prev;
        out.weapon_prev_held |= ds.weapon_prev_held;
        out.weapon_next |= ds.weapon_next;
        out.slide_held |= ds.slide_held;
        out.quick_save |= ds.quick_save;
        out.quick_load |= ds.quick_load;
        if (ds.aim_x * ds.aim_x + ds.aim_y * ds.aim_y) > 0.048 {
            out.aim_x = ds.aim_x;
            out.aim_y = ds.aim_y;
        }

        out
    }
}
