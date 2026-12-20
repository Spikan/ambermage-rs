//! Clean controller & keyboard input state for THE CUBE (zero legacy NES traits).

pub mod btn {
    pub const JUMP: u8 = 1 << 0;
    pub const SLIDE: u8 = 1 << 1;
    pub const MAP: u8 = 1 << 2;
    pub const PAUSE: u8 = 1 << 3;
    pub const UP: u8 = 1 << 4;
    pub const DOWN: u8 = 1 << 5;
    pub const LEFT: u8 = 1 << 6;
    pub const RIGHT: u8 = 1 << 7;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputState {
    pub buttons: u8,
}
