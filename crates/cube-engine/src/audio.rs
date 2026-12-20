//! Original pure-Rust 2A03 arcane-chiptune engine with 5 distinct floor tracks
//! (Dusk Citadel, Sunken Crypt, Clockwork Vault, Cinder Sanctum, Solar Spire)
//! plus Boss remix and 14 crisp procedural SFX.

use crate::apu::Apu;

const CPU_FREQ: f64 = 1_789_773.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    Jump,
    Skate,
    Deflect,
    Kill,
    Dash,
    ItemGet,
    Pickup,
    Hurt,
    Death,
    BossWin,
    Land,
    UiMove,
    UiConfirm,
    UiCancel,
    Bounce,
    Shatter,
    SpikesOut,
    VoiceMid,
    VoiceUp,
}

#[derive(Debug, Clone, Copy)]
struct ActiveSfx {
    kind: Sfx,
    frame: u16,
    duration: u16,
    param: u8,
}

pub struct ChiptuneEngine {
    music_apu: Apu,
    sfx_apu: Apu,
    active_sfx: Option<ActiveSfx>,
    prev_p1_hi: u8,
    prev_p2_hi: u8,
    prev_tri_hi: u8,
    step_tick: u32,
    step_idx: usize,
    pub music_enabled: bool,
    pub stereo_warm: bool,
    pub sample_rate: u32,
}

impl ChiptuneEngine {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let mut music_apu = Apu::new();
        music_apu.sample_rate = sr;
        music_apu.capture_audio = true;
        music_apu.stereo_warm = true;
        music_apu.write_reg(0x4015, 0x0F);
        music_apu.write_reg(0x4017, 0xC0);

        let mut sfx_apu = Apu::new();
        sfx_apu.sample_rate = sr;
        sfx_apu.capture_audio = true;
        sfx_apu.stereo_warm = true;
        sfx_apu.write_reg(0x4015, 0x0F);
        sfx_apu.write_reg(0x4017, 0xC0);

        Self {
            music_apu,
            sfx_apu,
            active_sfx: None,
            prev_p1_hi: 0xFF,
            prev_p2_hi: 0xFF,
            prev_tri_hi: 0xFF,
            step_tick: 0,
            step_idx: 0,
            music_enabled: true,
            stereo_warm: true,
            sample_rate: sr,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        self.sample_rate = s;
        self.music_apu.sample_rate = s;
        self.sfx_apu.sample_rate = s;
    }

    pub fn trigger(&mut self, kind: Sfx) {
        self.trigger_param(kind, 0);
    }

    pub fn trigger_bounce(&mut self, combo: u8) {
        self.trigger_param(Sfx::Bounce, combo);
    }

    pub fn trigger_voice(&mut self, rising: bool) {
        self.trigger_param(if rising { Sfx::VoiceUp } else { Sfx::VoiceMid }, 0);
    }

    fn sfx_priority(kind: Sfx) -> u8 {
        match kind {
            Sfx::Death | Sfx::BossWin | Sfx::ItemGet => 5,
            Sfx::Shatter | Sfx::Kill | Sfx::Hurt => 4,
            Sfx::Bounce | Sfx::Deflect | Sfx::SpikesOut | Sfx::Dash => 3,
            Sfx::Jump | Sfx::Pickup | Sfx::UiConfirm | Sfx::UiCancel => 2,
            Sfx::Skate | Sfx::Land | Sfx::UiMove | Sfx::VoiceMid | Sfx::VoiceUp => 1,
        }
    }

    fn trigger_param(&mut self, kind: Sfx, param: u8) {
        let duration = match kind {
            Sfx::Jump => 9,
            Sfx::Skate => 7,
            Sfx::Deflect => 10,
            Sfx::Kill => 16,
            Sfx::Dash => 10,
            Sfx::ItemGet => 36,
            Sfx::Pickup => 11,
            Sfx::Hurt => 15,
            Sfx::Death => 52,
            Sfx::BossWin => 68,
            Sfx::Land => 5,
            Sfx::UiMove => 3,
            Sfx::UiConfirm => 12,
            Sfx::UiCancel => 8,
            Sfx::Bounce => 26,
            Sfx::Shatter => 24,
            Sfx::SpikesOut => 11,
            Sfx::VoiceMid => 3,
            Sfx::VoiceUp => 6,
        };
        if let Some(cur) = self.active_sfx {
            let cur_p = Self::sfx_priority(cur.kind);
            let new_p = Self::sfx_priority(kind);
            // Protect high-impact SFX tails from being stomped by footsteps/UI/voice ticks.
            if new_p < cur_p && cur.frame < cur.duration.saturating_sub(2) {
                return;
            }
        }
        self.prev_p1_hi = 0xFF;
        self.prev_p2_hi = 0xFF;
        self.prev_tri_hi = 0xFF;
        self.active_sfx = Some(ActiveSfx { kind, frame: 0, duration, param });
    }

    pub fn reset_music(&mut self) {
        self.step_tick = 0;
        self.step_idx = 0;
    }

    pub fn step_frame_stereo(&mut self, playing_music: bool, boss_mode: bool) -> Vec<i16> {
        self.step_frame_stereo_floor(playing_music, boss_mode, 1)
    }

    pub fn step_frame_stereo_floor(
        &mut self,
        playing_music: bool,
        boss_mode: bool,
        floor: u32,
    ) -> Vec<i16> {
        self.music_apu.stereo_warm = self.stereo_warm;
        self.sfx_apu.stereo_warm = self.stereo_warm;
        self.music_apu.samples.clear();
        self.music_apu.stereo_samples.clear();
        self.sfx_apu.samples.clear();
        self.sfx_apu.stereo_samples.clear();

        if self.music_enabled && playing_music {
            self.tick_music(boss_mode, floor);
        } else {
            self.music_apu.write_reg(0x4000, 0x30);
            self.music_apu.write_reg(0x4004, 0x30);
            self.music_apu.write_reg(0x4008, 0x00);
            self.music_apu.write_reg(0x400C, 0x30);
        }

        self.tick_sfx();
        self.music_apu.step_cycles(29_780);
        self.sfx_apu.step_cycles(29_780);

        let m = self.music_apu.take_stereo_samples();
        let s = self.sfx_apu.take_stereo_samples();
        let pairs = (m.len() / 2).max(s.len() / 2);
        let mut out = vec![0i16; pairs * 2];
        for i in 0..pairs {
            let ml = m.get(i * 2).copied().unwrap_or(0) as i32;
            let mr = m.get(i * 2 + 1).copied().unwrap_or(0) as i32;
            let sl = s.get(i * 2).copied().unwrap_or(0) as i32;
            let sr = s.get(i * 2 + 1).copied().unwrap_or(0) as i32;
            out[i * 2] = ((ml * 6) / 10 + (sl * 8) / 10).clamp(-32767, 32767) as i16;
            out[i * 2 + 1] = ((mr * 6) / 10 + (sr * 8) / 10).clamp(-32767, 32767) as i16;
        }
        out
    }

    fn set_pulse(apu: &mut Apu, base: u16, duty: u8, vol: u8, freq_hz: f64) {
        if freq_hz <= 0.0 || vol == 0 {
            apu.write_reg(base, 0x30);
            return;
        }
        let timer = ((CPU_FREQ / (16.0 * freq_hz)) - 1.0).round().clamp(8.0, 2047.0) as u16;
        apu.write_reg(base, ((duty & 3) << 6) | 0x30 | (vol & 0x0F));
        apu.write_reg(base + 1, 0x00);
        apu.write_reg(base + 2, (timer & 0xFF) as u8);
        apu.write_reg(base + 3, 0xF8 | ((timer >> 8) as u8 & 7));
    }

    fn set_tri(apu: &mut Apu, freq_hz: f64) {
        if freq_hz <= 0.0 {
            apu.write_reg(0x4008, 0x00);
            return;
        }
        let timer = ((CPU_FREQ / (32.0 * freq_hz)) - 1.0).round().clamp(8.0, 2047.0) as u16;
        apu.write_reg(0x4008, 0xFF);
        apu.write_reg(0x4009, 0x00);
        apu.write_reg(0x400A, (timer & 0xFF) as u8);
        apu.write_reg(0x400B, 0xF8 | ((timer >> 8) as u8 & 7));
    }

    fn set_noise(apu: &mut Apu, vol: u8, period: u8, mode: bool) {
        if vol == 0 {
            apu.write_reg(0x400C, 0x30);
            return;
        }
        apu.write_reg(0x400C, 0x30 | (vol & 0x0F));
        apu.write_reg(0x400E, (if mode { 0x80 } else { 0x00 }) | (period & 0x0F));
        apu.write_reg(0x400F, 0xF8);
    }

    /// Phase-continuous SFX pulse writer: only writes `base+3` on note onset or hi-byte change
    /// so sweeps and sustained bells never suffer 60 Hz waveform-reset buzzing!
    fn sfx_pulse(apu: &mut Apu, base: u16, prev_hi: &mut u8, duty: u8, vol: u8, freq_hz: f64) {
        if freq_hz <= 0.0 || vol == 0 {
            apu.write_reg(base, 0x30);
            *prev_hi = 0xFF;
            return;
        }
        let timer = ((CPU_FREQ / (16.0 * freq_hz)) - 1.0).round().clamp(8.0, 2047.0) as u16;
        let hi = (timer >> 8) as u8 & 7;
        apu.write_reg(base, ((duty & 3) << 6) | 0x30 | (vol & 0x0F));
        apu.write_reg(base + 1, 0x00);
        apu.write_reg(base + 2, (timer & 0xFF) as u8);
        if *prev_hi != hi {
            apu.write_reg(base + 3, 0xF8 | hi);
            *prev_hi = hi;
        }
    }

    fn sfx_tri(apu: &mut Apu, prev_hi: &mut u8, freq_hz: f64) {
        if freq_hz <= 0.0 {
            apu.write_reg(0x4008, 0x00);
            *prev_hi = 0xFF;
            return;
        }
        let timer = ((CPU_FREQ / (32.0 * freq_hz)) - 1.0).round().clamp(8.0, 2047.0) as u16;
        let hi = (timer >> 8) as u8 & 7;
        apu.write_reg(0x4008, 0xFF);
        apu.write_reg(0x4009, 0x00);
        apu.write_reg(0x400A, (timer & 0xFF) as u8);
        if *prev_hi != hi {
            apu.write_reg(0x400B, 0xF8 | hi);
            *prev_hi = hi;
        }
    }

    fn midi_hz(note: i32) -> f64 {
        440.0 * 2.0f64.powf((note - 69) as f64 / 12.0)
    }

    fn tick_music(&mut self, boss_mode: bool, floor: u32) {
        let track_id = ((floor.saturating_sub(1)) % 5) as usize;
        // Distinct key, tempo, melody, bass, arp, and duty timbre per floor!
        let (frames_per_step, duty_lead, hat_period, bass, lead, arp): (
            u32,
            u8,
            u8,
            &[i32; 32],
            &[i32; 32],
            &[i32; 32],
        ) = if boss_mode {
            const B: [i32; 32] = [
                50, 50, 50, 0, 53, 53, 55, 57, 50, 50, 50, 0, 48, 48, 45, 45,
                46, 46, 46, 0, 50, 50, 53, 50, 45, 45, 48, 48, 52, 50, 48, 45,
            ];
            const L: [i32; 32] = [
                74, 74, 77, 81, 82, 81, 77, 74, 72, 72, 76, 79, 81, 79, 76, 72,
                70, 70, 74, 77, 79, 77, 74, 70, 69, 72, 74, 76, 77, 76, 74, 72,
            ];
            const A: [i32; 32] = [
                62, 65, 69, 74, 62, 65, 69, 74, 60, 64, 67, 72, 60, 64, 67, 72,
                58, 62, 65, 70, 58, 62, 65, 70, 57, 60, 64, 69, 57, 60, 64, 69,
            ];
            (5, 0, 2, &B, &L, &A)
        } else {
            match track_id {
                // Zone 1: FROST THRESHOLD — sparse haunting D-minor wind-bell nocturne (zero drum clutter)
                0 => {
                    const B: [i32; 32] = [
                        38, 0, 0, 0, 45, 0, 0, 0, 41, 0, 0, 0, 36, 0, 0, 0,
                        38, 0, 0, 0, 43, 0, 0, 0, 34, 0, 0, 0, 33, 0, 0, 0,
                    ];
                    const L: [i32; 32] = [
                        74, 0, 0, 77, 0, 0, 76, 0, 74, 0, 0, 0, 69, 0, 0, 0,
                        72, 0, 0, 74, 0, 0, 69, 0, 67, 0, 0, 69, 0, 0, 0, 0,
                    ];
                    const A: [i32; 32] = [
                        62, 0, 69, 0, 65, 0, 69, 0, 60, 0, 65, 0, 57, 0, 64, 0,
                        58, 0, 65, 0, 62, 0, 67, 0, 55, 0, 62, 0, 57, 0, 61, 0,
                    ];
                    (11, 2, 0, &B, &L, &A)
                }
                // Floor 2: SUNKEN CRYPT — atmospheric F# minor aquatic shimmer (112 BPM)
                1 => {
                    const B: [i32; 32] = [
                        42, 0, 0, 42, 0, 49, 0, 45, 40, 0, 0, 40, 0, 47, 0, 44,
                        38, 0, 0, 38, 0, 45, 0, 42, 37, 0, 42, 0, 44, 0, 49, 0,
                    ];
                    const L: [i32; 32] = [
                        66, 0, 73, 0, 78, 0, 76, 0, 73, 0, 69, 0, 71, 0, 68, 0,
                        69, 0, 73, 0, 76, 0, 74, 0, 73, 0, 69, 68, 66, 0, 0, 0,
                    ];
                    const A: [i32; 32] = [
                        54, 57, 61, 66, 54, 61, 66, 61, 52, 56, 59, 64, 52, 59, 64, 59,
                        50, 54, 57, 62, 50, 57, 62, 57, 49, 53, 56, 61, 49, 56, 61, 56,
                    ];
                    (9, 2, 0, &B, &L, &A)
                }
                // Floor 3: CLOCKWORK VAULT — sharp staccato A-minor gear march (150 BPM)
                2 => {
                    const B: [i32; 32] = [
                        45, 0, 57, 0, 45, 0, 55, 0, 43, 0, 55, 0, 43, 0, 52, 0,
                        41, 0, 53, 0, 41, 0, 52, 0, 40, 0, 52, 0, 47, 0, 40, 0,
                    ];
                    const L: [i32; 32] = [
                        69, 72, 76, 0, 74, 72, 71, 0, 67, 71, 74, 0, 72, 71, 69, 0,
                        65, 69, 72, 0, 76, 72, 69, 0, 71, 0, 74, 0, 76, 74, 72, 71,
                    ];
                    const A: [i32; 32] = [
                        57, 60, 64, 60, 57, 64, 60, 64, 55, 59, 62, 59, 55, 62, 59, 62,
                        53, 57, 60, 57, 53, 60, 57, 60, 52, 56, 59, 56, 52, 59, 56, 59,
                    ];
                    (6, 0, 3, &B, &L, &A)
                }
                // Floor 4: CINDER SANCTUM — aggressive driving C-minor inferno (160 BPM)
                3 => {
                    const B: [i32; 32] = [
                        48, 48, 48, 48, 51, 51, 50, 48, 46, 46, 46, 46, 50, 48, 46, 43,
                        44, 44, 44, 44, 48, 48, 46, 44, 43, 43, 46, 43, 47, 47, 48, 0,
                    ];
                    const L: [i32; 32] = [
                        72, 0, 75, 74, 72, 0, 79, 0, 77, 0, 75, 74, 70, 0, 74, 0,
                        75, 0, 79, 77, 75, 0, 72, 0, 74, 75, 74, 72, 71, 0, 74, 0,
                    ];
                    const A: [i32; 32] = [
                        60, 63, 67, 63, 60, 63, 67, 72, 58, 62, 65, 62, 58, 62, 65, 70,
                        56, 60, 63, 60, 56, 60, 63, 68, 55, 59, 62, 67, 55, 59, 62, 71,
                    ];
                    (5, 0, 4, &B, &L, &A)
                }
                // Floor 5: SOLAR SPIRE — soaring radiant D-minor finale anthem (166 BPM)
                _ => {
                    const B: [i32; 32] = [
                        50, 0, 50, 57, 50, 0, 57, 62, 48, 0, 48, 55, 48, 0, 55, 60,
                        46, 0, 46, 53, 46, 0, 53, 58, 45, 48, 52, 57, 50, 53, 57, 62,
                    ];
                    const L: [i32; 32] = [
                        74, 77, 81, 86, 0, 84, 81, 79, 72, 76, 79, 84, 0, 81, 79, 76,
                        70, 74, 77, 82, 0, 81, 77, 74, 76, 79, 81, 84, 86, 0, 86, 0,
                    ];
                    const A: [i32; 32] = [
                        62, 65, 69, 74, 77, 74, 69, 65, 60, 64, 67, 72, 76, 72, 67, 64,
                        58, 62, 65, 70, 74, 70, 65, 62, 57, 61, 64, 69, 74, 77, 81, 86,
                    ];
                    (5, 1, 1, &B, &L, &A)
                }
            }
        };

        if self.step_tick == 0 {
            let i = self.step_idx & 31;
            let b = bass[i];
            if b > 0 {
                Self::set_tri(&mut self.music_apu, Self::midi_hz(b));
            } else {
                Self::set_tri(&mut self.music_apu, 0.0);
            }
            let l = lead[i];
            if l > 0 {
                Self::set_pulse(&mut self.music_apu, 0x4000, duty_lead, 8, Self::midi_hz(l));
            }
            Self::set_pulse(&mut self.music_apu, 0x4004, 2, 4, Self::midi_hz(arp[i]));
            if i % 8 == 4 {
                Self::set_noise(&mut self.music_apu, 7, 5, false);
            } else if i % 2 == 0 {
                Self::set_noise(&mut self.music_apu, 3, hat_period, track_id == 2);
            } else {
                Self::set_noise(&mut self.music_apu, 0, 0, false);
            }
        } else if self.step_tick == frames_per_step / 2 + 1 {
            self.music_apu.write_reg(0x4000, 0x34);
            self.music_apu.write_reg(0x4004, 0x32);
            self.music_apu.write_reg(0x400C, 0x30);
        }

        self.step_tick += 1;
        if self.step_tick >= frames_per_step {
            self.step_tick = 0;
            self.step_idx = (self.step_idx + 1) & 31;
        }
    }

    fn tick_sfx(&mut self) {
        // Always silence all 4 SFX APU channels first so no previous SFX can ever stay stuck!
        self.sfx_apu.write_reg(0x4000, 0x30);
        self.sfx_apu.write_reg(0x4004, 0x30);
        self.sfx_apu.write_reg(0x4008, 0x00);
        self.sfx_apu.write_reg(0x400C, 0x30);

        let Some(mut s) = self.active_sfx else {
            return;
        };
        let f = s.frame as f64;
        let t = (f / (s.duration.max(1) as f64)).clamp(0.0, 1.0);
        let env = |peak: f64, curve: f64| -> u8 {
            (peak * (1.0 - t).powf(curve)).round().clamp(0.0, 14.0) as u8
        };
        let vib = (f * 0.72).sin();
        let apu = &mut self.sfx_apu;
        let p1 = &mut self.prev_p1_hi;
        let p2 = &mut self.prev_p2_hi;
        let tr = &mut self.prev_tri_hi;
        match s.kind {
            Sfx::Jump => {
                // Soft, springy Celeste/Hollow Knight-style lift (zero piercing chirp, zero phase click)
                let hz = 185.0 + 215.0 * t.powf(0.55);
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(6.5, 1.8), hz);
                if s.frame < 3 {
                    Self::sfx_tri(apu, tr, 130.0 + f * 24.0);
                }
                if s.frame < 2 {
                    Self::set_noise(apu, (3 - s.frame) as u8, 2, false);
                }
            }
            Sfx::Land => {
                // Subtle padded stone/ice thud (gentle, never fatiguing on repeat landings)
                Self::sfx_tri(apu, tr, 96.0 - 44.0 * t.powf(0.6));
                if s.frame < 3 {
                    Self::set_noise(apu, (5 - s.frame * 2).max(1) as u8, 11, false);
                }
            }
            Sfx::UiMove => {
                Self::sfx_pulse(apu, 0x4000, p1, 1, env(4.5, 2.0), 660.0 + t * 140.0);
            }
            Sfx::UiConfirm => {
                let hz = if s.frame < 4 { 660.0 } else { 990.0 };
                if s.frame == 4 {
                    *p1 = 0xFF;
                    *p2 = 0xFF;
                }
                let lv = if s.frame < 4 {
                    (7.0 * (1.0 - f / 5.0)).round() as u8
                } else {
                    (7.5 * (1.0 - (f - 4.0) / 8.0).powf(1.6)).round() as u8
                };
                Self::sfx_pulse(apu, 0x4000, p1, 1, lv, hz);
                Self::sfx_pulse(apu, 0x4004, p2, 0, lv / 2, hz * 1.5);
            }
            Sfx::UiCancel => {
                let hz = 390.0 - 150.0 * t.powf(0.75);
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(6.0, 1.9), hz);
            }
            Sfx::Bounce => {
                // Warm cathedral Tarnished Bell: smooth triangle body + pure harmonic fifth/octave shimmer!
                // (No harsh 2.756x square clash, no 60 Hz phase-reset buzzing.)
                let notes = [69, 71, 74, 76, 78, 81, 83, 86, 88];
                let n = notes[(s.param as usize).min(notes.len() - 1)];
                let hz = Self::midi_hz(n);
                let ring = if s.frame > 4 { vib * 1.6 } else { 0.0 };
                // Warm triangle bell fundamental stays clean for the first ~65% of the chime
                if s.frame < 16 {
                    Self::sfx_tri(apu, tr, (hz * 0.5) + ring * 0.5);
                }
                // Pure octave + soft fifth overtone (classic Castlevania/Shovel Knight bell voicing)
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(8.0, 1.75), hz + ring);
                Self::sfx_pulse(apu, 0x4004, p2, 0, env(5.0, 2.4), hz * 2.0 + ring);
                // Soft 1-frame wooden clapper tap
                if s.frame == 0 {
                    Self::set_noise(apu, 4, 2, false);
                }
            }
            Sfx::Shatter => {
                // Clean heavy crystalline ice break: low sub drop + harmonic descending ice shards
                let notes = [86, 81, 78, 74, 69];
                let idx = ((s.frame as usize) / 2).min(notes.len() - 1);
                let hz = Self::midi_hz(notes[idx]);
                if s.frame % 2 == 0 {
                    *p1 = 0xFF;
                }
                Self::sfx_pulse(apu, 0x4000, p1, 0, env(9.0, 1.6), hz);
                Self::sfx_pulse(apu, 0x4004, p2, 2, env(7.0, 1.9), 420.0 - 290.0 * t);
                if s.frame < 10 {
                    Self::sfx_tri(apu, tr, 145.0 - f * 10.0);
                }
                Self::set_noise(apu, env(10.0, 1.75), (3 + (t * 6.0) as u8).min(9), false);
            }
            Sfx::Skate => {
                // Quiet brushed snow/ice blade glide (clean airy noise, no piercing whine!)
                Self::set_noise(apu, env(4.5, 2.0), 1, false);
                if s.frame < 3 {
                    Self::sfx_pulse(apu, 0x4000, p1, 0, env(3.0, 2.2), 1180.0 + f * 140.0);
                }
            }
            Sfx::SpikesOut => {
                // Tight metallic lock-in: crisp 5th chime + short dry snap
                let hz = if s.frame < 2 { 660.0 + f * 220.0 } else { 990.0 };
                if s.frame == 2 {
                    *p1 = 0xFF;
                }
                Self::sfx_pulse(apu, 0x4000, p1, 0, env(8.0, 1.9), hz);
                Self::sfx_pulse(apu, 0x4004, p2, 1, env(5.0, 2.5), hz * 1.5);
                if s.frame < 2 {
                    Self::set_noise(apu, (5 - s.frame * 2) as u8, 2, false);
                }
            }
            Sfx::VoiceMid => {
                Self::sfx_pulse(apu, 0x4000, p1, 1, env(4.0, 1.8), 390.0 + f * 20.0);
            }
            Sfx::VoiceUp => {
                Self::sfx_pulse(apu, 0x4000, p1, 1, env(5.0, 1.6), 420.0 + 320.0 * t.powf(0.7));
            }
            Sfx::Deflect => {
                // Clean steel shield tink: pure fifth ping, short crisp decay (no harsh tritone buzz)
                let hz = if s.frame < 2 { 1175.0 } else { 1568.0 };
                if s.frame == 2 {
                    *p1 = 0xFF;
                }
                Self::sfx_pulse(apu, 0x4000, p1, 0, env(8.5, 1.9), hz);
                Self::sfx_pulse(apu, 0x4004, p2, 1, env(5.0, 2.6), hz * 1.5);
                if s.frame < 2 {
                    Self::set_noise(apu, (6 - s.frame * 3) as u8, 3, false);
                }
            }
            Sfx::Kill => {
                // Shovel Knight / Hollow Knight meaty hit: low punchy sub-thud + dry crack + clean drop
                let body = 240.0 - 185.0 * t.powf(0.5);
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(9.5, 1.6), body);
                if s.frame < 3 {
                    Self::sfx_pulse(apu, 0x4004, p2, 0, (7 - s.frame * 2) as u8, 920.0 - f * 220.0);
                }
                if s.frame < 9 {
                    Self::sfx_tri(apu, tr, 155.0 - f * 12.5);
                }
                Self::set_noise(apu, env(9.5, 2.0), (3 + (t * 6.0) as u8).min(9), false);
            }
            Sfx::Dash => {
                // Tight Celeste-style kinetic whoosh: quick low kick + smooth descending air sweep
                let hz = 460.0 - 290.0 * t.powf(0.6);
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(6.5, 1.85), hz);
                if s.frame < 5 {
                    Self::sfx_tri(apu, tr, 165.0 - f * 22.0);
                }
                Self::set_noise(apu, env(7.5, 1.7), (2 + (t * 5.0) as u8).min(7), false);
            }
            Sfx::ItemGet => {
                let notes = [74, 78, 81, 86, 90];
                let idx = ((s.frame as usize) / 6).min(notes.len() - 1);
                if s.frame % 6 == 0 {
                    *p1 = 0xFF;
                    *p2 = 0xFF;
                }
                let tail = if s.frame >= 24 {
                    (1.0 - (s.frame - 24) as f64 / 12.0).powf(1.4)
                } else {
                    1.0
                };
                let hz = Self::midi_hz(notes[idx]) + if s.frame >= 24 { vib * 2.5 } else { 0.0 };
                Self::sfx_pulse(apu, 0x4000, p1, 1, (9.5 * tail) as u8, hz);
                Self::sfx_pulse(apu, 0x4004, p2, 2, (6.0 * tail) as u8, Self::midi_hz(notes[idx] - 12));
                Self::sfx_tri(apu, tr, Self::midi_hz(notes[idx] - 24));
            }
            Sfx::Pickup => {
                let note = if s.frame < 3 { 83 } else { 90 };
                if s.frame == 3 {
                    *p1 = 0xFF;
                    *p2 = 0xFF;
                }
                let lv = if s.frame < 3 {
                    7
                } else {
                    (7.5 * (1.0 - (f - 3.0) / 8.0).powf(1.6)) as u8
                };
                Self::sfx_pulse(apu, 0x4000, p1, 1, lv, Self::midi_hz(note));
                Self::sfx_pulse(apu, 0x4004, p2, 0, lv / 2, Self::midi_hz(note + 12));
            }
            Sfx::Hurt => {
                // Solid dull impact bruise: heavy low thump + brief grit (not an annoying alarm)
                let hz = 195.0 - 115.0 * t.powf(0.55);
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(9.5, 1.5), hz.max(60.0));
                if s.frame < 6 {
                    Self::sfx_tri(apu, tr, 128.0 - f * 12.0);
                }
                Self::set_noise(apu, env(9.5, 1.8), (5 + (t * 5.0) as u8).min(11), false);
            }
            Sfx::Death => {
                let notes = [74, 70, 67, 62, 57, 50, 45];
                let idx = ((s.frame as usize) / 7).min(notes.len() - 1);
                if s.frame % 7 == 0 {
                    *p1 = 0xFF;
                    *p2 = 0xFF;
                }
                let hz = Self::midi_hz(notes[idx]) + vib * 4.5;
                Self::sfx_pulse(apu, 0x4000, p1, 2, env(9.5, 1.25), hz);
                Self::sfx_pulse(apu, 0x4004, p2, 1, env(5.0, 1.6), hz * 0.99);
                Self::sfx_tri(apu, tr, Self::midi_hz(notes[idx] - 12));
                if s.frame < 12 {
                    Self::set_noise(apu, (7.0 * (1.0 - f / 12.0)) as u8, 4, false);
                }
            }
            Sfx::BossWin => {
                let notes = [74, 78, 81, 86, 88, 90, 93, 98];
                let idx = ((s.frame as usize) / 7).min(notes.len() - 1);
                if s.frame % 7 == 0 {
                    *p1 = 0xFF;
                    *p2 = 0xFF;
                }
                let tail = if s.frame >= 48 {
                    (1.0 - (s.frame - 48) as f64 / 20.0).powf(1.3)
                } else {
                    1.0
                };
                let hz = Self::midi_hz(notes[idx]) + if s.frame >= 42 { vib * 3.0 } else { 0.0 };
                Self::sfx_pulse(apu, 0x4000, p1, 1, (9.5 * tail) as u8, hz);
                Self::sfx_pulse(apu, 0x4004, p2, 2, (6.5 * tail) as u8, Self::midi_hz(notes[idx] - 5));
                Self::sfx_tri(apu, tr, Self::midi_hz(notes[idx] - 24));
            }
        }
        s.frame += 1;
        if s.frame >= s.duration {
            self.active_sfx = None;
        } else {
            self.active_sfx = Some(s);
        }
    }
}
