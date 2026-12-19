//! Lightweight NES 2A03 APU synthesizer (Pulse 1, Pulse 2, Triangle, Noise).
//! Produces mono PCM i16 samples at 44100 Hz.

const CPU_FREQ: f64 = 1_789_773.0;
pub const SAMPLE_RATE: u32 = 44_100;

const DUTY_TABLE: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1, 0, 0, 0],
    [1, 0, 0, 1, 1, 1, 1, 1],
];

const TRIANGLE_SEQ: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0,
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
];

const LENGTH_TABLE: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14,
    12, 16, 24, 18, 48, 20, 96, 22, 192, 24, 72, 26, 16, 28, 32, 30,
];

const NOISE_PERIODS: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

#[derive(Default, Clone)]
struct Pulse {
    enabled: bool,
    duty: u8,
    length_halt: bool,
    const_vol: bool,
    vol_or_period: u8,
    sweep_enable: bool,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_reload: bool,
    sweep_div: u8,
    timer_period: u16,
    timer: u16,
    seq_pos: u8,
    length: u8,
    env_start: bool,
    env_div: u8,
    env_decay: u8,
    is_ch1: bool,
}

impl Pulse {
    fn write(&mut self, reg: u16, val: u8) {
        match reg {
            0 => {
                self.duty = (val >> 6) & 3;
                self.length_halt = (val & 0x20) != 0;
                self.const_vol = (val & 0x10) != 0;
                self.vol_or_period = val & 0x0F;
            }
            1 => {
                self.sweep_enable = (val & 0x80) != 0;
                self.sweep_period = (val >> 4) & 7;
                self.sweep_negate = (val & 0x08) != 0;
                self.sweep_shift = val & 7;
                self.sweep_reload = true;
            }
            2 => self.timer_period = (self.timer_period & 0x0700) | (val as u16),
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (((val as u16) & 7) << 8);
                if self.enabled {
                    self.length = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.seq_pos = 0;
                self.env_start = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period;
            self.seq_pos = (self.seq_pos + 1) & 7;
        } else {
            self.timer -= 1;
        }
    }

    fn clock_envelope(&mut self) {
        if self.env_start {
            self.env_start = false;
            self.env_decay = 15;
            self.env_div = self.vol_or_period;
        } else if self.env_div == 0 {
            self.env_div = self.vol_or_period;
            if self.env_decay > 0 {
                self.env_decay -= 1;
            } else if self.length_halt {
                self.env_decay = 15;
            }
        } else {
            self.env_div -= 1;
        }
    }

    fn target_period(&self) -> i32 {
        let change = (self.timer_period >> self.sweep_shift) as i32;
        if self.sweep_negate {
            let extra = if self.is_ch1 { 1 } else { 0 };
            self.timer_period as i32 - change - extra
        } else {
            self.timer_period as i32 + change
        }
    }

    fn clock_length_and_sweep(&mut self) {
        if !self.length_halt && self.length > 0 {
            self.length -= 1;
        }
        let target = self.target_period();
        let mute = self.timer_period < 8 || target > 0x7FF;
        if self.sweep_div == 0 && self.sweep_enable && self.sweep_shift > 0 && !mute && target >= 0 {
            self.timer_period = target as u16;
        }
        if self.sweep_div == 0 || self.sweep_reload {
            self.sweep_div = self.sweep_period;
            self.sweep_reload = false;
        } else {
            self.sweep_div -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || self.timer_period < 8 || self.target_period() > 0x7FF {
            return 0;
        }
        if DUTY_TABLE[self.duty as usize][self.seq_pos as usize] == 0 {
            return 0;
        }
        if self.const_vol {
            self.vol_or_period
        } else {
            self.env_decay
        }
    }
}

#[derive(Default, Clone)]
struct Triangle {
    enabled: bool,
    control: bool,
    linear_reload_val: u8,
    linear_reload: bool,
    linear_counter: u8,
    timer_period: u16,
    timer: u16,
    seq_pos: u8,
    length: u8,
}

impl Triangle {
    fn write(&mut self, reg: u16, val: u8) {
        match reg {
            0 => {
                self.control = (val & 0x80) != 0;
                self.linear_reload_val = val & 0x7F;
            }
            2 => self.timer_period = (self.timer_period & 0x0700) | (val as u16),
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (((val as u16) & 7) << 8);
                if self.enabled {
                    self.length = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.linear_reload = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period;
            if self.length > 0 && self.linear_counter > 0 && self.timer_period >= 2 {
                self.seq_pos = (self.seq_pos + 1) & 31;
            }
        } else {
            self.timer -= 1;
        }
    }

    fn clock_linear(&mut self) {
        if self.linear_reload {
            self.linear_counter = self.linear_reload_val;
        } else if self.linear_counter > 0 {
            self.linear_counter -= 1;
        }
        if !self.control {
            self.linear_reload = false;
        }
    }

    fn clock_length(&mut self) {
        if !self.control && self.length > 0 {
            self.length -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || self.linear_counter == 0 || self.timer_period < 2 {
            return 0;
        }
        TRIANGLE_SEQ[self.seq_pos as usize]
    }
}

#[derive(Clone)]
struct Noise {
    enabled: bool,
    length_halt: bool,
    const_vol: bool,
    vol_or_period: u8,
    mode: bool,
    timer_period: u16,
    timer: u16,
    lfsr: u16,
    length: u8,
    env_start: bool,
    env_div: u8,
    env_decay: u8,
}

impl Default for Noise {
    fn default() -> Self {
        Self {
            enabled: false,
            length_halt: false,
            const_vol: false,
            vol_or_period: 0,
            mode: false,
            timer_period: NOISE_PERIODS[0],
            timer: 0,
            lfsr: 1,
            length: 0,
            env_start: false,
            env_div: 0,
            env_decay: 0,
        }
    }
}

impl Noise {
    fn write(&mut self, reg: u16, val: u8) {
        match reg {
            0 => {
                self.length_halt = (val & 0x20) != 0;
                self.const_vol = (val & 0x10) != 0;
                self.vol_or_period = val & 0x0F;
            }
            2 => {
                self.mode = (val & 0x80) != 0;
                self.timer_period = NOISE_PERIODS[(val & 0x0F) as usize];
            }
            3 => {
                if self.enabled {
                    self.length = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.env_start = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period;
            let bit = if self.mode { 6 } else { 1 };
            let feedback = (self.lfsr & 1) ^ ((self.lfsr >> bit) & 1);
            self.lfsr = (self.lfsr >> 1) | (feedback << 14);
        } else {
            self.timer -= 1;
        }
    }

    fn clock_envelope(&mut self) {
        if self.env_start {
            self.env_start = false;
            self.env_decay = 15;
            self.env_div = self.vol_or_period;
        } else if self.env_div == 0 {
            self.env_div = self.vol_or_period;
            if self.env_decay > 0 {
                self.env_decay -= 1;
            } else if self.length_halt {
                self.env_decay = 15;
            }
        } else {
            self.env_div -= 1;
        }
    }

    fn clock_length(&mut self) {
        if !self.length_halt && self.length > 0 {
            self.length -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || (self.lfsr & 1) != 0 {
            return 0;
        }
        if self.const_vol {
            self.vol_or_period
        } else {
            self.env_decay
        }
    }
}

#[derive(Clone)]
pub struct Apu {
    p1: Pulse,
    p2: Pulse,
    tri: Triangle,
    noise: Noise,
    frame_mode_5: bool,
    frame_step: u32,
    sample_acc: f64,
    odd_cycle: bool,
    pub samples: Vec<i16>,
    pub stereo_samples: Vec<i16>,
    pub capture_audio: bool,
    pub stereo_warm: bool,
    pub sample_rate: u32,
    hp_prev_in: f64,
    hp_prev_out: f64,
    hp_prev_in_l: f64,
    hp_prev_out_l: f64,
    hp_prev_in_r: f64,
    hp_prev_out_r: f64,
    lp_l: f64,
    lp_r: f64,
}

impl Default for Apu {
    fn default() -> Self {
        Self::new()
    }
}

impl Apu {
    pub fn new() -> Self {
        let mut p1 = Pulse::default();
        p1.is_ch1 = true;
        Self {
            p1,
            p2: Pulse::default(),
            tri: Triangle::default(),
            noise: Noise::default(),
            frame_mode_5: false,
            frame_step: 0,
            sample_acc: 0.0,
            odd_cycle: false,
            samples: Vec::with_capacity(1024),
            stereo_samples: Vec::with_capacity(2048),
            capture_audio: true,
            stereo_warm: true,
            sample_rate: SAMPLE_RATE,
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
            hp_prev_in_l: 0.0,
            hp_prev_out_l: 0.0,
            hp_prev_in_r: 0.0,
            hp_prev_out_r: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    pub fn write_reg(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x4003 => self.p1.write(addr - 0x4000, val),
            0x4004..=0x4007 => self.p2.write(addr - 0x4004, val),
            0x4008..=0x400B => self.tri.write(addr - 0x4008, val),
            0x400C..=0x400F => self.noise.write(addr - 0x400C, val),
            0x4015 => {
                self.p1.enabled = (val & 0x01) != 0;
                if !self.p1.enabled { self.p1.length = 0; }
                self.p2.enabled = (val & 0x02) != 0;
                if !self.p2.enabled { self.p2.length = 0; }
                self.tri.enabled = (val & 0x04) != 0;
                if !self.tri.enabled { self.tri.length = 0; }
                self.noise.enabled = (val & 0x08) != 0;
                if !self.noise.enabled { self.noise.length = 0; }
            }
            0x4017 => {
                self.frame_mode_5 = (val & 0x80) != 0;
                self.frame_step = 0;
                if self.frame_mode_5 {
                    self.clock_quarter();
                    self.clock_half();
                }
            }
            _ => {}
        }
    }

    pub fn read_status(&self) -> u8 {
        let mut s = 0u8;
        if self.p1.length > 0 { s |= 0x01; }
        if self.p2.length > 0 { s |= 0x02; }
        if self.tri.length > 0 { s |= 0x04; }
        if self.noise.length > 0 { s |= 0x08; }
        s
    }

    fn clock_quarter(&mut self) {
        self.p1.clock_envelope();
        self.p2.clock_envelope();
        self.tri.clock_linear();
        self.noise.clock_envelope();
    }

    fn clock_half(&mut self) {
        self.p1.clock_length_and_sweep();
        self.p2.clock_length_and_sweep();
        self.tri.clock_length();
        self.noise.clock_length();
    }

    pub fn step_cycles(&mut self, cycles: u32) {
        let step_inc = (self.sample_rate as f64) / CPU_FREQ;
        for _ in 0..cycles {
            self.tri.clock_timer();
            if self.odd_cycle {
                self.p1.clock_timer();
                self.p2.clock_timer();
                self.noise.clock_timer();
            }
            self.odd_cycle = !self.odd_cycle;

            self.frame_step += 1;
            if self.frame_mode_5 {
                match self.frame_step {
                    7457 => self.clock_quarter(),
                    14913 => { self.clock_quarter(); self.clock_half(); }
                    22371 => self.clock_quarter(),
                    37281 => {
                        self.clock_quarter();
                        self.clock_half();
                        self.frame_step = 0;
                    }
                    _ => {}
                }
            } else {
                match self.frame_step {
                    7457 => self.clock_quarter(),
                    14913 => { self.clock_quarter(); self.clock_half(); }
                    22371 => self.clock_quarter(),
                    29829 => {
                        self.clock_quarter();
                        self.clock_half();
                        self.frame_step = 0;
                    }
                    _ => {}
                }
            }

            if self.capture_audio {
                self.sample_acc += step_inc;
                if self.sample_acc >= 1.0 {
                    self.sample_acc -= 1.0;
                    let p1 = self.p1.output() as f64;
                    let p2 = self.p2.output() as f64;
                    let t = self.tri.output() as f64;
                    let n = self.noise.output() as f64;
                    let pulse_out = if p1 + p2 > 0.0 {
                        95.88 / (8128.0 / (p1 + p2) + 100.0)
                    } else {
                        0.0
                    };
                    let tnd_out = if t + n > 0.0 {
                        159.79 / (1.0 / (t / 8227.0 + n / 12241.0) + 100.0)
                    } else {
                        0.0
                    };
                    let mixed = pulse_out + tnd_out;
                    // Gentle DC-blocking high-pass filter (mono path).
                    let y = 0.996 * (self.hp_prev_out + mixed - self.hp_prev_in);
                    self.hp_prev_in = mixed;
                    self.hp_prev_out = y;
                    let s = (y * 24000.0).clamp(-32767.0, 32767.0) as i16;
                    self.samples.push(s);

                    if self.stereo_warm {
                        // Subtle musical stereo spread:
                        //   Pulse 1 slightly left (70/30), Pulse 2 slightly right (30/70),
                        //   Triangle centered (50/50), Noise very slightly left (55/45).
                        let p1_mix = if p1 + p2 > 0.0 {
                            (p1 / (p1 + p2)) * pulse_out
                        } else {
                            0.0
                        };
                        let p2_mix = pulse_out - p1_mix;
                        let tri_mix = if t + n > 0.0 {
                            ((t / 8227.0) / (t / 8227.0 + n / 12241.0)) * tnd_out
                        } else {
                            0.0
                        };
                        let noise_mix = tnd_out - tri_mix;

                        let raw_l = 0.72 * p1_mix + 0.28 * p2_mix + 0.50 * tri_mix + 0.55 * noise_mix;
                        let raw_r = 0.28 * p1_mix + 0.72 * p2_mix + 0.50 * tri_mix + 0.45 * noise_mix;
                        // Separate clean L/R DC block + gentle CRT RC low-pass warmth (~10 kHz).
                        let raw_l = raw_l * 1.45;
                        let raw_r = raw_r * 1.45;
                        let dc_l = 0.996 * (self.hp_prev_out_l + raw_l - self.hp_prev_in_l);
                        self.hp_prev_in_l = raw_l;
                        self.hp_prev_out_l = dc_l;
                        let dc_r = 0.996 * (self.hp_prev_out_r + raw_r - self.hp_prev_in_r);
                        self.hp_prev_in_r = raw_r;
                        self.hp_prev_out_r = dc_r;
                        self.lp_l += 0.58 * (dc_l - self.lp_l);
                        self.lp_r += 0.58 * (dc_r - self.lp_r);
                        let sl = (self.lp_l * 24000.0).clamp(-32767.0, 32767.0) as i16;
                        let sr = (self.lp_r * 24000.0).clamp(-32767.0, 32767.0) as i16;
                        self.stereo_samples.push(sl);
                        self.stereo_samples.push(sr);
                    } else {
                        self.stereo_samples.push(s);
                        self.stereo_samples.push(s);
                    }
                }
            }
        }
    }

    pub fn take_samples(&mut self) -> Vec<i16> {
        self.stereo_samples.clear();
        std::mem::take(&mut self.samples)
    }

    pub fn take_stereo_samples(&mut self) -> Vec<i16> {
        self.samples.clear();
        std::mem::take(&mut self.stereo_samples)
    }
}
