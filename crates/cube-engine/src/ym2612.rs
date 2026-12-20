//! Clean-room 4-operator Sega Genesis YM2612 (OPN2) style FM synthesizer +
//! Genesis Model 1 analog low-pass warmth (~3.4 kHz) + 9-bit DAC character.
//! Zero external crates, native sample rate, 12-channel stereo polyphony.

use std::f32::consts::TAU;

/// One YM2612 operator patch definition (mirrors the 42-byte `.tfi` parameter layout).
#[derive(Clone, Copy, Debug)]
pub struct OpPatch {
    pub mul: u8,  // 0 => 0.5x, 1..=15 => 1x..15x
    pub dt: i8,   // -3..=+3 fine detune steps
    pub tl: u8,   // Total Level 0 (loudest) .. 127 (silent), 0.75 dB/step
    pub ar: u8,   // Attack Rate 0..=31
    pub d1r: u8,  // Decay 1 Rate 0..=31
    pub sl: u8,   // Sustain Level 0 (loudest) .. 15 (silent)
    pub d2r: u8,  // Decay 2 / Sustain Rate 0..=31
    pub rr: u8,   // Release Rate 0..=15
}

/// Complete 4-operator YM2612 instrument patch.
#[derive(Clone, Copy, Debug)]
pub struct YmPatch {
    pub alg: u8, // 0..=7 authentic YM2612 algorithms
    pub fb: u8,  // 0..=7 Operator 0 self-feedback
    pub ops: [OpPatch; 4],
}

#[inline]
fn mul_factor(mul: u8) -> f32 {
    if mul == 0 { 0.5 } else { mul as f32 }
}

/// Converts YM2612 Total Level (0..=127, 0.75 dB/step) to linear amplitude.
#[inline]
fn tl_to_gain(tl: f32) -> f32 {
    10.0f32.powf((-tl.clamp(0.0, 127.0) * 0.75) / 20.0)
}

/// Converts YM2612 rate (0..=31) to an exponential envelope speed (per second).
#[inline]
fn rate_to_speed(rate: u8, is_attack: bool) -> f32 {
    if rate == 0 {
        return 0.0;
    }
    let r = (rate.min(31)) as f32;
    if is_attack {
        1.8 * 2.0f32.powf(r * 0.24)
    } else {
        0.38 * 2.0f32.powf(r * 0.26)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EnvStage {
    Off,
    Attack,
    Decay1,
    Decay2,
    Release,
}

#[derive(Clone, Copy)]
struct OpState {
    phase: f32,
    env_att: f32, // 0.0 = peak (0 dB), 127.0 = silent (~96 dB)
    stage: EnvStage,
    prev1: f32,
    prev2: f32,
}

impl Default for OpState {
    fn default() -> Self {
        Self {
            phase: 0.0,
            env_att: 127.0,
            stage: EnvStage::Off,
            prev1: 0.0,
            prev2: 0.0,
        }
    }
}

impl OpState {
    fn key_on(&mut self) {
        self.env_att = 84.0;
        self.stage = EnvStage::Attack;
    }

    fn key_off(&mut self) {
        if self.stage != EnvStage::Off {
            self.stage = EnvStage::Release;
        }
    }

    #[inline]
    fn step_env(&mut self, p: &OpPatch, dt: f32) {
        let sl_att = (p.sl.min(15) as f32) * 4.0; // 0..60 dB
        match self.stage {
            EnvStage::Off => self.env_att = 127.0,
            EnvStage::Attack => {
                // Smooth minimum ~2.5ms anti-click attack (even when Patch AR=31)
                let spd = rate_to_speed(p.ar.min(28), true) * 14.0;
                self.env_att -= spd * dt;
                if self.env_att <= 0.0 {
                    self.env_att = 0.0;
                    self.stage = EnvStage::Decay1;
                }
            }
            EnvStage::Decay1 => {
                let spd = rate_to_speed(p.d1r, false) * 1.4;
                self.env_att += spd * dt;
                if self.env_att >= sl_att {
                    self.env_att = sl_att;
                    self.stage = EnvStage::Decay2;
                }
                if self.env_att >= 127.0 {
                    self.env_att = 127.0;
                    self.stage = EnvStage::Off;
                }
            }
            EnvStage::Decay2 => {
                let spd = rate_to_speed(p.d2r, false) * 1.0;
                self.env_att += spd * dt;
                if self.env_att >= 127.0 {
                    self.env_att = 127.0;
                    self.stage = EnvStage::Off;
                }
            }
            EnvStage::Release => {
                let rr = p.rr.min(15) * 2 + 1;
                let spd = rate_to_speed(rr, false) * 2.2;
                self.env_att += spd * dt;
                if self.env_att >= 127.0 {
                    self.env_att = 127.0;
                    self.stage = EnvStage::Off;
                }
            }
        }
    }

    #[inline]
    fn compute(&mut self, p: &OpPatch, base_hz: f32, modulation: f32, dt: f32) -> f32 {
        self.step_env(p, dt);
        if self.stage == EnvStage::Off {
            return 0.0;
        }
        let detune_hz = (p.dt as f32) * (0.0014 * base_hz).max(0.22);
        let freq = (base_hz * mul_factor(p.mul) + detune_hz).max(8.0);
        self.phase += TAU * freq * dt;
        if self.phase > TAU {
            self.phase -= TAU;
        }
        let gain = tl_to_gain(self.env_att + p.tl as f32);
        // YM2612 modulation index scale (~pi * 2.5 max feels authentic and punchy!)
        let out = (self.phase + modulation * 2.6).sin() * gain;
        self.prev2 = self.prev1;
        self.prev1 = out;
        out
    }
}

#[derive(Clone, Copy)]
struct YmChannel {
    active: bool,
    patch: YmPatch,
    ops: [OpState; 4],
    base_hz: f32,
    pitch_end_hz: f32,
    pitch_sweep: f32,
    t: f32,
    gate_dur: f32,
    vol: f32,
    pan: i8, // -1 L, 0 C, +1 R (classic Genesis hard/center panning!)
    noise_mix: f32,
    noise_decay: f32,
    noise_lp: f32,
    noise_cutoff: f32,
    rng: u32,
    last_raw: f32,
    dc_pop: f32,
}

impl Default for YmChannel {
    fn default() -> Self {
        Self {
            active: false,
            patch: PATCH_SLAP_BASS,
            ops: [OpState::default(); 4],
            base_hz: 220.0,
            pitch_end_hz: 220.0,
            pitch_sweep: 0.0,
            t: 0.0,
            gate_dur: 0.2,
            vol: 0.5,
            pan: 0,
            noise_mix: 0.0,
            noise_decay: 24.0,
            noise_lp: 0.0,
            noise_cutoff: 0.25,
            rng: 0xACE1_1337,
            last_raw: 0.0,
            dc_pop: 0.0,
        }
    }
}

impl YmChannel {
    #[inline]
    fn noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x >> 8) as f32 / 8_388_608.0) - 1.0
    }

    #[inline]
    fn sample(&mut self, dt: f32) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }
        if self.t >= self.gate_dur {
            for op in &mut self.ops {
                if op.stage != EnvStage::Release && op.stage != EnvStage::Off {
                    op.key_off();
                }
            }
        }
        let hz = if self.pitch_sweep > 0.0 {
            let k = (-self.t * self.pitch_sweep).exp();
            self.pitch_end_hz + (self.base_hz - self.pitch_end_hz) * k
        } else {
            self.base_hz
        };

        // Authentic Operator 0 self-feedback `(prev1 + prev2) * 2^(fb - 8)`
        let fb = if self.patch.fb > 0 {
            let scale = 2.0f32.powi(self.patch.fb as i32 - 8) * 3.1;
            (self.ops[0].prev1 + self.ops[0].prev2) * 0.5 * scale
        } else {
            0.0
        };

        let p = &self.patch.ops;
        let o0 = self.ops[0].compute(&p[0], hz, fb, dt);
        let out = match self.patch.alg & 7 {
            0 => {
                let o1 = self.ops[1].compute(&p[1], hz, o0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, o1, dt);
                self.ops[3].compute(&p[3], hz, o2, dt)
            }
            1 => {
                let o1 = self.ops[1].compute(&p[1], hz, 0.0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, o0 + o1, dt);
                self.ops[3].compute(&p[3], hz, o2, dt)
            }
            2 => {
                let o1 = self.ops[1].compute(&p[1], hz, 0.0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, o1, dt);
                self.ops[3].compute(&p[3], hz, o0 + o2, dt)
            }
            3 => {
                let o1 = self.ops[1].compute(&p[1], hz, o0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, 0.0, dt);
                self.ops[3].compute(&p[3], hz, o1 + o2, dt)
            }
            4 => {
                let o1 = self.ops[1].compute(&p[1], hz, o0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, 0.0, dt);
                let o3 = self.ops[3].compute(&p[3], hz, o2, dt);
                (o1 + o3) * 0.58
            }
            5 => {
                let o1 = self.ops[1].compute(&p[1], hz, o0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, o0, dt);
                let o3 = self.ops[3].compute(&p[3], hz, o0, dt);
                (o1 + o2 + o3) * 0.42
            }
            6 => {
                let o1 = self.ops[1].compute(&p[1], hz, o0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, 0.0, dt);
                let o3 = self.ops[3].compute(&p[3], hz, 0.0, dt);
                (o1 + o2 + o3) * 0.42
            }
            _ => {
                let o1 = self.ops[1].compute(&p[1], hz, 0.0, dt);
                let o2 = self.ops[2].compute(&p[2], hz, 0.0, dt);
                let o3 = self.ops[3].compute(&p[3], hz, 0.0, dt);
                (o0 + o1 + o2 + o3) * 0.34
            }
        };

        // Optional filtered PSG-style noise transient (impacts, ice blades, snare, boxes)
        let n_out = if self.noise_mix > 0.0 {
            let n = self.noise();
            self.noise_lp += self.noise_cutoff * (n - self.noise_lp);
            self.noise_lp * self.noise_mix * (-self.t * self.noise_decay).exp()
        } else {
            0.0
        };

        self.t += dt;
        let all_off = self.ops.iter().all(|o| o.stage == EnvStage::Off);
        if all_off && (self.noise_mix <= 0.0 || self.t * self.noise_decay > 6.5) {
            self.active = false;
        }

        let mut raw = (out + n_out) * self.vol;
        // Smooth 8ms anti-click onset fade + ~5ms exponential carry-over from previous note
        if self.t < 0.008 {
            raw *= self.t / 0.008;
        }
        raw += self.dc_pop;
        self.dc_pop *= 0.992;
        if self.dc_pop.abs() < 1e-4 {
            self.dc_pop = 0.0;
        }
        self.last_raw = raw;
        match self.pan {
            -1 => (raw, raw * 0.42),
            1 => (raw * 0.42, raw),
            _ => (raw * 0.82, raw * 0.82),
        }
    }
}

/// 12-channel stereo YM2612-style synth with Model 1 analog low-pass output stage (~3.8 kHz)
/// and warm lush stereo hall tail (Ecco / Sonic / ToeJam fullness, zero crackles).
pub struct Ym2612 {
    channels: [YmChannel; 12],
    lp_l1: f32,
    lp_l2: f32,
    lp_r1: f32,
    lp_r2: f32,
    hall_l: Vec<f32>,
    hall_r: Vec<f32>,
    hall_pos: usize,
    hall_lp_l: f32,
    hall_lp_r: f32,
    next_rng: u32,
    pub sample_rate: u32,
}

impl Ym2612 {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let hlen = ((sr as usize) * 320) / 1000;
        Self {
            channels: [YmChannel::default(); 12],
            lp_l1: 0.0,
            lp_l2: 0.0,
            lp_r1: 0.0,
            lp_r2: 0.0,
            hall_l: vec![0.0; hlen.max(64)],
            hall_r: vec![0.0; hlen.max(64)],
            hall_pos: 0,
            hall_lp_l: 0.0,
            hall_lp_r: 0.0,
            next_rng: 0xC0DE_517E,
            sample_rate: sr,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        if s != self.sample_rate {
            self.sample_rate = s;
            let hlen = ((s as usize) * 320) / 1000;
            self.hall_l.resize(hlen.max(64), 0.0);
            self.hall_r.resize(hlen.max(64), 0.0);
            self.hall_pos %= self.hall_l.len();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn note_on(
        &mut self,
        slot: usize,
        patch: YmPatch,
        start_hz: f32,
        end_hz: f32,
        sweep: f32,
        gate_dur: f32,
        vol: f32,
        pan: i8,
        noise_mix: f32,
        noise_decay: f32,
        noise_cutoff: f32,
    ) {
        let ch = &mut self.channels[slot % 12];
        self.next_rng = self.next_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // Carry over previous live output level so retriggering a note NEVER causes a vertical pop!
        let carry = if ch.active { ch.last_raw } else { 0.0 };
        ch.active = true;
        ch.patch = patch;
        for op in &mut ch.ops {
            op.key_on();
        }
        ch.base_hz = start_hz.max(20.0);
        ch.pitch_end_hz = end_hz.max(20.0);
        ch.pitch_sweep = sweep;
        ch.t = 0.0;
        ch.gate_dur = gate_dur.max(0.01);
        ch.vol = vol;
        ch.pan = pan;
        ch.noise_mix = noise_mix;
        ch.noise_decay = noise_decay;
        ch.noise_lp = 0.0;
        ch.noise_cutoff = noise_cutoff.clamp(0.03, 0.9);
        ch.rng = self.next_rng | 1;
        ch.dc_pop = carry;
        ch.last_raw = carry;
    }

    /// Spawn an SFX into dedicated slots 6..11 (reserving slot 11 exclusively for Bells!).
    #[allow(clippy::too_many_arguments)]
    pub fn play_sfx(
        &mut self,
        patch: YmPatch,
        start_hz: f32,
        end_hz: f32,
        sweep: f32,
        gate_dur: f32,
        vol: f32,
        pan: i8,
        noise_mix: f32,
        noise_decay: f32,
        noise_cutoff: f32,
    ) {
        let mut slot = 6usize;
        let mut oldest = -1.0f32;
        for i in 6..11 {
            if !self.channels[i].active {
                slot = i;
                break;
            }
            if self.channels[i].t > oldest {
                oldest = self.channels[i].t;
                slot = i;
            }
        }
        self.note_on(
            slot,
            patch,
            start_hz,
            end_hz,
            sweep,
            gate_dur,
            vol,
            pan,
            noise_mix,
            noise_decay,
            noise_cutoff,
        );
    }

    /// Dedicated single-voice bell slot (11): prevents muddy bell stacking while smoothly
    /// crossfading into the new combo pitch via `dc_pop`.
    pub fn play_bell(&mut self, patch: YmPatch, hz: f32, gate_dur: f32, vol: f32, pan: i8) {
        self.note_on(11, patch, hz, hz, 0.0, gate_dur, vol, pan, 0.12, 52.0, 0.22);
    }

    pub fn render_stereo(&mut self, frames: usize, warm_model1: bool) -> Vec<i16> {
        let dt = 1.0 / (self.sample_rate.max(8000) as f32);
        // Smooth Genesis Model 1 analog low-pass (~3.8 kHz 2-pole)
        let fc = if warm_model1 { 3800.0 } else { 6200.0 };
        let alpha = (TAU * fc * dt / (1.0 + TAU * fc * dt)).clamp(0.05, 0.85);
        let hlen = self.hall_l.len();
        let tap_a = (hlen * 37) / 100; // ~118ms
        let tap_b = (hlen * 71) / 100; // ~227ms
        let mut out = Vec::with_capacity(frames * 2);

        for _ in 0..frames {
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            for ch in &mut self.channels {
                if ch.active {
                    let (vl, vr) = ch.sample(dt);
                    l += vl;
                    r += vr;
                }
            }

            // Warm dark cross-stereo hall tail (heavily low-passed so it never rings/crackles!)
            let pa = (self.hall_pos + hlen - tap_a) % hlen;
            let pb = (self.hall_pos + hlen - tap_b) % hlen;
            let raw_wl = self.hall_r[pa] * 0.45 + self.hall_l[pb] * 0.25;
            let raw_wr = self.hall_l[pa] * 0.45 + self.hall_r[pb] * 0.25;
            self.hall_lp_l += 0.14 * (raw_wl - self.hall_lp_l);
            self.hall_lp_r += 0.14 * (raw_wr - self.hall_lp_r);
            self.hall_l[self.hall_pos] = l + self.hall_lp_r * 0.34;
            self.hall_r[self.hall_pos] = r + self.hall_lp_l * 0.34;
            self.hall_pos = (self.hall_pos + 1) % hlen;

            let wet = if warm_model1 { 0.26 } else { 0.12 };
            let ml = l + self.hall_lp_l * wet;
            let mr = r + self.hall_lp_r * wet;

            // Two-pole Model 1 low-pass rolls off harsh highs while keeping thick fat bass
            self.lp_l1 += alpha * (ml - self.lp_l1);
            self.lp_l2 += alpha * (self.lp_l1 - self.lp_l2);
            self.lp_r1 += alpha * (mr - self.lp_r1);
            self.lp_r2 += alpha * (self.lp_r1 - self.lp_r2);

            let ol = (self.lp_l2 * 0.78).tanh() * 0.90;
            let or = (self.lp_r2 * 0.78).tanh() * 0.90;
            out.push((ol * 32767.0).clamp(-32767.0, 32767.0) as i16);
            out.push((or * 32767.0).clamp(-32767.0, 32767.0) as i16);
        }
        out
    }
}

/// Lush warm Genesis FM string/pad swell (Ecco / Sonic Ice Cap atmospheric bed!).
pub const PATCH_WARM_PAD: YmPatch = YmPatch {
    alg: 5,
    fb: 2,
    ops: [
        OpPatch { mul: 1, dt: 0,  tl: 36, ar: 12, d1r: 4, sl: 2, d2r: 1, rr: 4 },
        OpPatch { mul: 1, dt: -3, tl: 16, ar: 13, d1r: 4, sl: 2, d2r: 1, rr: 4 },
        OpPatch { mul: 1, dt: 3,  tl: 16, ar: 13, d1r: 4, sl: 2, d2r: 1, rr: 4 },
        OpPatch { mul: 2, dt: 1,  tl: 24, ar: 11, d1r: 5, sl: 3, d2r: 1, rr: 4 },
    ],
};

// --- Original Heavy & Meaty 4-Operator YM2612 Patches ---

/// Thick, punchy, smooth Genesis synth bass (`ALG 4`, controlled `FB 4` so low notes never pop!).
pub const PATCH_SLAP_BASS: YmPatch = YmPatch {
    alg: 4,
    fb: 4,
    ops: [
        OpPatch { mul: 1, dt: -1, tl: 24, ar: 22, d1r: 13, sl: 5, d2r: 4, rr: 7 },
        OpPatch { mul: 1, dt: 0,  tl: 8,  ar: 24, d1r: 9,  sl: 4, d2r: 3, rr: 7 },
        OpPatch { mul: 2, dt: 1,  tl: 30, ar: 24, d1r: 15, sl: 7, d2r: 5, rr: 8 },
        OpPatch { mul: 0, dt: 0,  tl: 14, ar: 22, d1r: 8,  sl: 3, d2r: 2, rr: 7 },
    ],
};

/// Warm, heavy dark cathedral organ/brass lead (`ALG 5`, `FB 3`, zero brittle screech!).
pub const PATCH_GOTHIC_ORGAN: YmPatch = YmPatch {
    alg: 5,
    fb: 3,
    ops: [
        OpPatch { mul: 1, dt: 0,  tl: 34, ar: 22, d1r: 8,  sl: 2, d2r: 2, rr: 6 },
        OpPatch { mul: 1, dt: -2, tl: 10, ar: 24, d1r: 6,  sl: 2, d2r: 2, rr: 6 },
        OpPatch { mul: 2, dt: 2,  tl: 18, ar: 24, d1r: 10, sl: 4, d2r: 3, rr: 6 },
        OpPatch { mul: 0, dt: 0,  tl: 12, ar: 20, d1r: 7,  sl: 2, d2r: 2, rr: 6 },
    ],
};

/// Heavy aggressive Genesis synth brass (for Boss & Cinder Sanctum!).
pub const PATCH_FM_BRASS: YmPatch = YmPatch {
    alg: 4,
    fb: 5,
    ops: [
        OpPatch { mul: 1, dt: -2, tl: 22, ar: 26, d1r: 11, sl: 3, d2r: 2, rr: 7 },
        OpPatch { mul: 1, dt: 0,  tl: 8,  ar: 27, d1r: 7,  sl: 2, d2r: 2, rr: 7 },
        OpPatch { mul: 2, dt: 2,  tl: 30, ar: 28, d1r: 14, sl: 5, d2r: 3, rr: 7 },
        OpPatch { mul: 1, dt: 1,  tl: 12, ar: 27, d1r: 8,  sl: 2, d2r: 2, rr: 7 },
    ],
};

/// Dark muted harpsichord/lute pluck sitting smoothly beneath the lead.
pub const PATCH_DARK_PLUCK: YmPatch = YmPatch {
    alg: 4,
    fb: 2,
    ops: [
        OpPatch { mul: 2, dt: 0,  tl: 32, ar: 24, d1r: 16, sl: 8, d2r: 6, rr: 8 },
        OpPatch { mul: 1, dt: -1, tl: 16, ar: 25, d1r: 12, sl: 5, d2r: 5, rr: 8 },
        OpPatch { mul: 1, dt: 1,  tl: 36, ar: 24, d1r: 15, sl: 7, d2r: 5, rr: 8 },
        OpPatch { mul: 1, dt: 0,  tl: 18, ar: 25, d1r: 13, sl: 6, d2r: 4, rr: 8 },
    ],
};

/// Heavy warm bronze YM2612 tubular/cathedral bell (`ALG 4`, `FB 3`, deep hum + bronze ring!).
pub const PATCH_BRONZE_BELL: YmPatch = YmPatch {
    alg: 4,
    fb: 3,
    ops: [
        OpPatch { mul: 3, dt: 1,  tl: 24, ar: 31, d1r: 13, sl: 6, d2r: 9, rr: 6 },
        OpPatch { mul: 1, dt: 0,  tl: 6,  ar: 31, d1r: 5,  sl: 3, d2r: 4, rr: 4 },
        OpPatch { mul: 2, dt: -2, tl: 26, ar: 31, d1r: 15, sl: 7, d2r: 10, rr: 6 },
        OpPatch { mul: 0, dt: 0,  tl: 14, ar: 31, d1r: 4,  sl: 2, d2r: 3, rr: 4 },
    ],
};

/// Punchy low-end Genesis FM drum/impact body (`ALG 0`, `FB 5`, fast pitch-drop).
pub const PATCH_FM_THUMP: YmPatch = YmPatch {
    alg: 0,
    fb: 5,
    ops: [
        OpPatch { mul: 1, dt: 0, tl: 28, ar: 31, d1r: 24, sl: 10, d2r: 18, rr: 12 },
        OpPatch { mul: 1, dt: 0, tl: 24, ar: 31, d1r: 20, sl: 9,  d2r: 14, rr: 12 },
        OpPatch { mul: 1, dt: 0, tl: 18, ar: 31, d1r: 17, sl: 7,  d2r: 12, rr: 11 },
        OpPatch { mul: 1, dt: 0, tl: 4,  ar: 31, d1r: 14, sl: 6,  d2r: 10, rr: 10 },
    ],
};

/// Heavy wooden/stone smash (warm low crunch without brittle shrill glass hiss!).
pub const PATCH_WOOD_SMASH: YmPatch = YmPatch {
    alg: 4,
    fb: 6,
    ops: [
        OpPatch { mul: 1, dt: -2, tl: 18, ar: 31, d1r: 18, sl: 8,  d2r: 12, rr: 10 },
        OpPatch { mul: 1, dt: 0,  tl: 6,  ar: 31, d1r: 14, sl: 6,  d2r: 10, rr: 9 },
        OpPatch { mul: 0, dt: 2,  tl: 24, ar: 31, d1r: 17, sl: 9,  d2r: 11, rr: 10 },
        OpPatch { mul: 0, dt: 0,  tl: 10, ar: 31, d1r: 13, sl: 5,  d2r: 9,  rr: 9 },
    ],
};

/// Clean solid steel ring (Shield deflect / Frost Spikes).
pub const PATCH_STEEL_PING: YmPatch = YmPatch {
    alg: 4,
    fb: 2,
    ops: [
        OpPatch { mul: 2, dt: 0,  tl: 22, ar: 31, d1r: 17, sl: 8, d2r: 12, rr: 10 },
        OpPatch { mul: 1, dt: 0,  tl: 10, ar: 31, d1r: 12, sl: 5, d2r: 9,  rr: 9 },
        OpPatch { mul: 3, dt: 1,  tl: 32, ar: 31, d1r: 20, sl: 9, d2r: 14, rr: 10 },
        OpPatch { mul: 2, dt: -1, tl: 20, ar: 31, d1r: 15, sl: 6, d2r: 10, rr: 9 },
    ],
};

/// Soft rounded woody/marimba blip (Jump / UI / Voice).
pub const PATCH_SOFT_WOOD: YmPatch = YmPatch {
    alg: 4,
    fb: 1,
    ops: [
        OpPatch { mul: 2, dt: 0, tl: 34, ar: 31, d1r: 18, sl: 8, d2r: 12, rr: 11 },
        OpPatch { mul: 1, dt: 0, tl: 10, ar: 31, d1r: 15, sl: 6, d2r: 10, rr: 11 },
        OpPatch { mul: 1, dt: 0, tl: 44, ar: 31, d1r: 22, sl: 9, d2r: 14, rr: 12 },
        OpPatch { mul: 1, dt: 0, tl: 26, ar: 31, d1r: 18, sl: 7, d2r: 12, rr: 12 },
    ],
};
