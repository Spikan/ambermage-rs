//! Decoupling traits separating game logic/simulation from host I/O backends.
//! Phase 2 swaps raw PPU/APU implementations behind these interfaces.

/// Standard NES controller button bitmask (matches shift order on $4016/$4017).
pub mod btn {
    pub const A: u8 = 1 << 0;
    pub const B: u8 = 1 << 1;
    pub const SELECT: u8 = 1 << 2;
    pub const START: u8 = 1 << 3;
    pub const UP: u8 = 1 << 4;
    pub const DOWN: u8 = 1 << 5;
    pub const LEFT: u8 = 1 << 6;
    pub const RIGHT: u8 = 1 << 7;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputState {
    pub p1: u8,
    pub p2: u8,
}

pub trait Renderer {
    fn present(&mut self, width: usize, height: usize, rgba: &[u8]);
}

pub trait AudioSink {
    fn push_samples(&mut self, samples: &[i16]);
}
