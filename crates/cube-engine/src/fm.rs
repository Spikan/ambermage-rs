//! Sega Genesis / YM2612-style polyphonic stereo FM synthesizer + filtered noise foley
//! + subtle gothic cathedral plate echo. Zero external crates, native sample rate (48 kHz).

use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub enum FmPatch {
    /// Lush YM2612 tubular/cathedral bell with decaying inharmonic partials & stereo shimmer.
    Bell,
    /// Soft, springy rounded pop-lift (low-fatigue platformer jump).
    Jump,
    /// Subtle padded stone/ice landing thump.
    Land,
    /// Brushed snow/ice blade glide (band-shaped noise + tiny icy shimmer).
    Skate,
    /// Tight kinetic air whoosh + low punch (dash / launch).
    Dash,
    /// Clean steel fifth ping (shield deflect).
    Deflect,
    /// Razor crystalline blade lock-in (frost spikes).
    SpikesOut,
    /// Heavy physical impact crack + sub thud (enemy kill).
    Kill,
    /// Multi-shard crystalline ice explosion (iron-rime barrier break).
    Shatter,
    /// Solid low bruise hit (player hurt).
    Hurt,
    /// Bright dual-chime crystal sparkle (coin / heart pickup).
    Pickup,
    /// Subtle woody/glass UI tick.
    UiMove,
    /// Warm two-tone crystalline UI confirm.
    UiConfirm,
    /// Soft descending UI cancel.
    UiCancel,
    /// Quirky soft rounded Cube voice blip.
    Voice { rising: bool },
    /// Music: deep warm FM bass.
    MusicBass,
    /// Music: expressive gothic FM organ/lead.
    MusicLead { bright: bool },
    /// Music: shimmering glassy FM bell-arp.
    MusicArp,
    /// Music: crisp soft hi-hat / snare tick.
    MusicHat,
}

#[derive(Clone, Copy)]
pub struct FmVoice {
    active: bool,
    patch: FmPatch,
    t: f32,
    dur: f32,
    freq: f32,
    vol: f32,
    pan: f32, // -1.0 left .. +1.0 right
    ph_c: f32,
    ph_m1: f32,
    ph_m2: f32,
    ph_sub: f32,
    lp: f32,
    hp: f32,
    rng: u32,
}

impl Default for FmVoice {
    fn default() -> Self {
        Self {
            active: false,
            patch: FmPatch::UiMove,
            t: 0.0,
            dur: 0.1,
            freq: 440.0,
            vol: 0.0,
            pan: 0.0,
            ph_c: 0.0,
            ph_m1: 0.0,
            ph_m2: 0.0,
            ph_sub: 0.0,
            lp: 0.0,
            hp: 0.0,
            rng: 0x1234_5678,
        }
    }
}

impl FmVoice {
    #[inline]
    fn white_noise(&mut self) -> f32 {
        // Fast xorshift32 noise in -1.0..1.0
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
        let u = (self.t / self.dur).clamp(0.0, 1.0);
        let s = match self.patch {
            FmPatch::Bell => {
                // Classic YM2612 cathedral bell:
                // - Warm fundamental (1.0x) decaying slowly
                // - Metallic tierce/quint shimmer (2.0x + 2.756x) decaying faster
                // - Soft 12ms wooden clapper transient!
                // - Stereo chorus spread via twin carrier phase offset
                let env_c = (-self.t * 3.1).exp() * (1.0 - (-self.t * 420.0).exp());
                let env_m1 = (-self.t * 7.5).exp();
                let env_m2 = (-self.t * 14.0).exp();
                let f = self.freq;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                self.ph_m2 += TAU * (f * 2.756) * dt;
                self.ph_sub += TAU * (f * 0.5) * dt;
                let mod1 = self.ph_m1.sin() * 1.15 * env_m1;
                let mod2 = self.ph_m2.sin() * 0.72 * env_m2;
                let body = (self.ph_c + mod1 + mod2).sin() * env_c;
                let hum = self.ph_sub.sin() * 0.28 * (-self.t * 2.2).exp();
                let tap_n = self.white_noise() * (-self.t * 190.0).exp() * 0.35;
                self.lp += 0.28 * (tap_n - self.lp);
                // Slight stereo beating using shifted harmonic
                let l = (body + hum + self.lp * 0.8 + (self.ph_c + 0.18).sin() * 0.12 * env_c) * self.vol;
                let r = (body + hum + self.lp * 0.8 + (self.ph_c - 0.18).sin() * 0.12 * env_c) * self.vol;
                self.advance(dt);
                return (l, r);
            }
            FmPatch::Jump => {
                // Soft, bouncy platformer lift (zero harshness)
                let f = 190.0 + 290.0 * u.powf(0.45);
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                let env = (1.0 - u).powf(1.8) * (1.0 - (-self.t * 600.0).exp());
                let m = self.ph_m1.sin() * 0.45 * (1.0 - u).powf(2.4);
                let n = self.white_noise() * (-self.t * 95.0).exp() * 0.18;
                self.lp += 0.35 * (n - self.lp);
                (self.ph_c + m).sin() * env * 0.75 + self.lp
            }
            FmPatch::Land => {
                // Subtle padded stone/ice thud
                let f = 115.0 * (-self.t * 14.0).exp() + 44.0;
                self.ph_c += TAU * f * dt;
                let env = (-self.t * 26.0).exp();
                let n = self.white_noise() * (-self.t * 48.0).exp() * 0.45;
                self.lp += 0.14 * (n - self.lp);
                self.ph_c.sin() * env * 0.55 + self.lp
            }
            FmPatch::Skate => {
                // Crisp brushed ice-blade hiss (band-passed noise + subtle frost glint)
                let n = self.white_noise();
                self.lp += 0.42 * (n - self.lp);
                self.hp += 0.08 * (self.lp - self.hp);
                let bp = self.lp - self.hp;
                let env = (1.0 - u).powf(1.5) * (1.0 - (-self.t * 280.0).exp());
                bp * env * 0.75
            }
            FmPatch::Dash => {
                // Tight Celeste-style kinetic whoosh + warm sub kick
                let f = 190.0 * (-self.t * 16.0).exp() + 58.0;
                self.ph_c += TAU * f * dt;
                let n = self.white_noise();
                let cutoff = 0.48 * (1.0 - u * 0.65) + 0.08;
                self.lp += cutoff * (n - self.lp);
                self.hp += 0.04 * (self.lp - self.hp);
                let env = (1.0 - u).powf(1.5) * (1.0 - (-self.t * 400.0).exp());
                self.ph_c.sin() * (-self.t * 20.0).exp() * 0.52 + (self.lp - self.hp) * env * 0.75
            }
            FmPatch::Deflect => {
                // Crisp steel shield ping (FM bell-steel ratio 1:2.0 + 1:3.0)
                let f = self.freq;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                self.ph_m2 += TAU * (f * 3.0) * dt;
                let env = (-self.t * 15.0).exp();
                let m = self.ph_m1.sin() * 1.4 * (-self.t * 28.0).exp()
                    + self.ph_m2.sin() * 0.9 * (-self.t * 36.0).exp();
                let n = self.white_noise() * (-self.t * 140.0).exp() * 0.3;
                (self.ph_c + m).sin() * env * 0.75 + n
            }
            FmPatch::SpikesOut => {
                // Razor-sharp crystalline SHING!
                let f = self.freq * (1.0 + 0.35 * (1.0 - u).powf(2.0));
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.5) * dt;
                let env = (-self.t * 12.0).exp() * (1.0 - (-self.t * 500.0).exp());
                let m = self.ph_m1.sin() * 1.2 * (-self.t * 20.0).exp();
                let n = self.white_noise() * (-self.t * 60.0).exp() * 0.28;
                (self.ph_c + m).sin() * env * 0.65 + n
            }
            FmPatch::Kill => {
                // Meaty physical smash: punchy sub-bass drop + dry snap + crisp FM crack
                let f = 175.0 * (-self.t * 14.0).exp() + 42.0;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.01) * dt;
                let sub = (self.ph_c + self.ph_m1.sin() * 0.9 * (-self.t * 24.0).exp()).sin()
                    * (-self.t * 11.0).exp();
                let n = self.white_noise();
                self.lp += 0.32 * (n - self.lp);
                let crack = self.lp * (-self.t * 18.0).exp() * 0.68;
                sub * 0.85 + crack
            }
            FmPatch::Shatter => {
                // Big crystalline glass/ice explosion: sub drop + shimmering FM scatter + hiss tail
                let sub_f = 135.0 * (-self.t * 10.0).exp() + 36.0;
                self.ph_sub += TAU * sub_f * dt;
                let f = self.freq * (1.0 - u * 0.28);
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.76) * dt;
                self.ph_m2 += TAU * (f * 1.498) * dt;
                let bell = (self.ph_c + self.ph_m1.sin() * 1.6 * (-self.t * 9.0).exp()).sin()
                    * (-self.t * 7.5).exp()
                    * 0.55;
                let n = self.white_noise();
                self.lp += 0.45 * (n - self.lp);
                self.ph_sub.sin() * (-self.t * 9.0).exp() * 0.7 + bell + self.lp * (-self.t * 6.5).exp() * 0.55
            }
            FmPatch::Hurt => {
                // Heavy low bruise thump + gritty crunch
                let f = 148.0 * (-self.t * 11.0).exp() + 48.0;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 1.414) * dt;
                let env = (-self.t * 9.5).exp();
                let body = (self.ph_c + self.ph_m1.sin() * 1.3 * (-self.t * 16.0).exp()).sin() * env;
                let n = self.white_noise() * (-self.t * 18.0).exp() * 0.45;
                self.lp += 0.22 * (n - self.lp);
                body * 0.8 + self.lp
            }
            FmPatch::Pickup => {
                // Bright dual-note crystalline coin/heart sparkle
                let f = if u < 0.28 { self.freq } else { self.freq * 1.5 };
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                let env = (1.0 - u).powf(1.5) * (1.0 - (-self.t * 500.0).exp());
                let m = self.ph_m1.sin() * 0.65 * (1.0 - u).powf(2.0);
                (self.ph_c + m).sin() * env * 0.7
            }
            FmPatch::UiMove => {
                self.ph_c += TAU * self.freq * dt;
                let env = (-self.t * 55.0).exp();
                self.ph_c.sin() * env * 0.65
            }
            FmPatch::UiConfirm => {
                let f = if u < 0.34 { self.freq } else { self.freq * 1.498 };
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                let env = (1.0 - u).powf(1.7) * (1.0 - (-self.t * 420.0).exp());
                (self.ph_c + self.ph_m1.sin() * 0.5 * (-self.t * 14.0).exp()).sin() * env * 0.72
            }
            FmPatch::UiCancel => {
                let f = self.freq * (1.0 - u * 0.32);
                self.ph_c += TAU * f * dt;
                let env = (1.0 - u).powf(1.8);
                self.ph_c.sin() * env * 0.65
            }
            FmPatch::Voice { rising } => {
                let f = if rising {
                    self.freq * (1.0 + u * 0.45)
                } else {
                    self.freq * (1.0 + u * 0.08)
                };
                self.ph_c += TAU * f * dt;
                let env = (1.0 - u).powf(1.6) * (1.0 - (-self.t * 400.0).exp());
                self.ph_c.sin() * env * 0.55
            }
            FmPatch::MusicBass => {
                // Warm punchy YM2612 slap/sub bass
                let f = self.freq;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 1.0) * dt;
                let env = (1.0 - u).powf(1.35) * (1.0 - (-self.t * 320.0).exp());
                let m = self.ph_m1.sin() * 0.95 * (-self.t * 9.0).exp();
                (self.ph_c + m).sin() * env * 0.85
            }
            FmPatch::MusicLead { bright } => {
                // Expressive 16-bit gothic FM organ/brass with subtle vibrato
                let vib = (self.t * 32.0).sin() * 0.004 * (self.t * 6.0).min(1.0);
                let f = self.freq * (1.0 + vib);
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                self.ph_m2 += TAU * (f * 3.0) * dt;
                let env = (1.0 - u).powf(1.25) * (1.0 - (-self.t * 140.0).exp());
                let idx = if bright { 1.15 } else { 0.65 };
                let m = self.ph_m1.sin() * idx * (-self.t * 4.5).exp()
                    + self.ph_m2.sin() * (idx * 0.35) * (-self.t * 7.0).exp();
                (self.ph_c + m).sin() * env * 0.72
            }
            FmPatch::MusicArp => {
                // Glassy gothic bell-harpsichord arpeggio
                let f = self.freq;
                self.ph_c += TAU * f * dt;
                self.ph_m1 += TAU * (f * 2.0) * dt;
                let env = (-self.t * 5.2).exp() * (1.0 - (-self.t * 320.0).exp());
                let m = self.ph_m1.sin() * 0.55 * (-self.t * 9.0).exp();
                (self.ph_c + m).sin() * env * 0.55
            }
            FmPatch::MusicHat => {
                let n = self.white_noise();
                self.lp += 0.55 * (n - self.lp);
                self.hp += 0.25 * (self.lp - self.hp);
                (self.lp - self.hp) * (-self.t * 68.0).exp() * 0.45
            }
        } * self.vol;

        self.advance(dt);
        let l_gain = ((1.0 - self.pan) * 0.5).clamp(0.0, 1.0);
        let r_gain = ((1.0 + self.pan) * 0.5).clamp(0.0, 1.0);
        (s * (0.35 + 0.65 * l_gain), s * (0.35 + 0.65 * r_gain))
    }

    #[inline]
    fn advance(&mut self, dt: f32) {
        self.t += dt;
        if self.t >= self.dur {
            self.active = false;
        }
    }
}

pub struct FmSynth {
    voices: [FmVoice; 16],
    next_rng: u32,
    echo_l: Vec<f32>,
    echo_r: Vec<f32>,
    echo_pos: usize,
    pub sample_rate: u32,
}

impl FmSynth {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let echo_len = ((sr as usize) * 260) / 1000;
        Self {
            voices: [FmVoice::default(); 16],
            next_rng: 0x9E37_79B9,
            echo_l: vec![0.0; echo_len.max(64)],
            echo_r: vec![0.0; echo_len.max(64)],
            echo_pos: 0,
            sample_rate: sr,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        if s != self.sample_rate {
            self.sample_rate = s;
            let echo_len = ((s as usize) * 260) / 1000;
            self.echo_l.resize(echo_len.max(64), 0.0);
            self.echo_r.resize(echo_len.max(64), 0.0);
            self.echo_pos %= self.echo_l.len();
        }
    }

    pub fn spawn(&mut self, patch: FmPatch, freq: f32, dur_sec: f32, vol: f32, pan: f32) {
        // Pick first inactive voice, or steal the oldest one (largest t/dur).
        let mut slot = 0usize;
        let mut best_age = -1.0f32;
        for (i, v) in self.voices.iter().enumerate() {
            if !v.active {
                slot = i;
                break;
            }
            let age = v.t / v.dur.max(0.001);
            if age > best_age {
                best_age = age;
                slot = i;
            }
        }
        self.next_rng = self.next_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.voices[slot] = FmVoice {
            active: true,
            patch,
            t: 0.0,
            dur: dur_sec.max(0.01),
            freq: freq.max(20.0),
            vol,
            pan: pan.clamp(-1.0, 1.0),
            ph_c: 0.0,
            ph_m1: 0.0,
            ph_m2: 0.0,
            ph_sub: 0.0,
            lp: 0.0,
            hp: 0.0,
            rng: self.next_rng | 1,
        };
    }

    pub fn render_stereo(&mut self, frames: usize, echo_wet: f32) -> Vec<i16> {
        let dt = 1.0 / (self.sample_rate.max(8000) as f32);
        let elen = self.echo_l.len();
        let tap1 = (elen * 38) / 100; // ~99ms
        let tap2 = (elen * 72) / 100; // ~187ms
        let mut out = Vec::with_capacity(frames * 2);

        for _ in 0..frames {
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            for v in &mut self.voices {
                if v.active {
                    let (vl, vr) = v.sample(dt);
                    l += vl;
                    r += vr;
                }
            }

            // Subtle cross-stereo cathedral plate echo
            let p1 = (self.echo_pos + elen - tap1) % elen;
            let p2 = (self.echo_pos + elen - tap2) % elen;
            let wl = self.echo_r[p1] * 0.42 + self.echo_l[p2] * 0.24;
            let wr = self.echo_l[p1] * 0.42 + self.echo_r[p2] * 0.24;
            self.echo_l[self.echo_pos] = l + wr * 0.28;
            self.echo_r[self.echo_pos] = r + wl * 0.28;
            self.echo_pos = (self.echo_pos + 1) % elen;

            let ol = (l + wl * echo_wet).tanh() * 0.85;
            let or = (r + wr * echo_wet).tanh() * 0.85;
            out.push((ol * 32767.0).clamp(-32767.0, 32767.0) as i16);
            out.push((or * 32767.0).clamp(-32767.0, 32767.0) as i16);
        }
        out
    }
}
