//! Clean controller & keyboard input state for THE CUBE (zero legacy NES traits).

pub mod btn {
    pub const JUMP: u16 = 1 << 0;
    pub const SLIDE: u16 = 1 << 1;
    pub const MAP: u16 = 1 << 2;
    pub const PAUSE: u16 = 1 << 3;
    pub const UP: u16 = 1 << 4;
    pub const DOWN: u16 = 1 << 5;
    pub const LEFT: u16 = 1 << 6;
    pub const RIGHT: u16 = 1 << 7;
    pub const CANCEL: u16 = 1 << 8;
    pub const ESCAPE: u16 = 1 << 9;
    pub const SLICK: u16 = 1 << 10;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputState {
    pub buttons: u16,
}
