//! Original pure-Rust 2A03 arcane-chiptune music sequencer and SFX engine.

use crate::apu::Apu;

const CPU_FREQ: f64 = 1_789_773.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    Jump,
    Cast,
    ChargeRelease,
    Hit,
    Deflect,
    Kill,
    Dash,
    DoorOpen,
    ItemGet,
    Pickup,
    Hurt,
    Death,
    BossWin,
}

#[derive(Debug, Clone, Copy)]
struct ActiveSfx {
    kind: Sfx,
    frame: u16,
    duration: u16,
}

pub struct ChiptuneEngine {
    music_apu: Apu,
    sfx_apu: Apu,
    active_sfx: Option<ActiveSfx>,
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
        let duration = match kind {
            Sfx::Jump => 8,
            Sfx::Cast => 6,
            Sfx::ChargeRelease => 18,
            Sfx::Hit => 6,
            Sfx::Deflect => 7,
            Sfx::Kill => 13,
            Sfx::Dash => 10,
            Sfx::DoorOpen => 14,
            Sfx::ItemGet => 28,
            Sfx::Pickup => 10,
            Sfx::Hurt => 16,
            Sfx::Death => 44,
            Sfx::BossWin => 56,
        };
        // Don't let low-priority cast/hit clobber big fanfares or charged Sunblasts!
        if let Some(cur) = self.active_sfx {
            if matches!(cur.kind, Sfx::ItemGet | Sfx::BossWin | Sfx::Death | Sfx::ChargeRelease)
                && matches!(kind, Sfx::Cast | Sfx::Hit | Sfx::Jump | Sfx::Deflect)
            {
                return;
            }
        }
        self.active_sfx = Some(ActiveSfx { kind, frame: 0, duration });
    }

    pub fn reset_music(&mut self) {
        self.step_tick = 0;
        self.step_idx = 0;
    }

    pub fn step_frame_stereo(&mut self, playing_music: bool, boss_mode: bool) -> Vec<i16> {
        self.music_apu.stereo_warm = self.stereo_warm;
        self.sfx_apu.stereo_warm = self.stereo_warm;
        self.music_apu.samples.clear();
        self.music_apu.stereo_samples.clear();
        self.sfx_apu.samples.clear();
        self.sfx_apu.stereo_samples.clear();

        if self.music_enabled && playing_music {
            self.tick_music(boss_mode);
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
            out[i * 2] = ((ml * 5) / 10 + (sl * 11) / 10).clamp(-32767, 32767) as i16;
            out[i * 2 + 1] = ((mr * 5) / 10 + (sr * 11) / 10).clamp(-32767, 32767) as i16;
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

    fn midi_hz(note: i32) -> f64 {
        440.0 * 2.0f64.powf((note - 69) as f64 / 12.0)
    }

    fn tick_music(&mut self, boss_mode: bool) {
        let frames_per_step = if boss_mode { 5 } else { 7 };
        const BASS: [i32; 32] = [
            50, 50, 0, 50, 53, 50, 55, 57,  50, 50, 0, 50, 48, 0, 45, 0,
            46, 46, 0, 46, 50, 46, 53, 50,  45, 45, 48, 45, 43, 45, 48, 0,
        ];
        const LEAD: [i32; 32] = [
            74, 0, 77, 0, 81, 0, 79, 77,  74, 0, 72, 0, 69, 0, 72, 74,
            77, 0, 81, 82, 81, 0, 77, 0,  76, 0, 74, 0, 72, 0, 69, 0,
        ];
        const BOSS_LEAD: [i32; 32] = [
            74, 74, 77, 81, 82, 81, 77, 74,  72, 72, 76, 79, 81, 79, 76, 72,
            70, 70, 74, 77, 79, 77, 74, 70,  69, 72, 74, 76, 77, 76, 74, 72,
        ];
        const ARP: [i32; 32] = [
            62, 65, 69, 74, 62, 65, 69, 74,  62, 65, 69, 72, 60, 64, 67, 72,
            58, 62, 65, 70, 58, 62, 65, 70,  57, 60, 64, 69, 57, 60, 64, 69,
        ];

        if self.step_tick == 0 {
            let i = self.step_idx & 31;
            let b = BASS[i];
            if b > 0 { Self::set_tri(&mut self.music_apu, Self::midi_hz(b)); }
            else { Self::set_tri(&mut self.music_apu, 0.0); }
            let l = if boss_mode { BOSS_LEAD[i] } else { LEAD[i] };
            if l > 0 { Self::set_pulse(&mut self.music_apu, 0x4000, if boss_mode { 0 } else { 1 }, 8, Self::midi_hz(l)); }
            Self::set_pulse(&mut self.music_apu, 0x4004, 2, 4, Self::midi_hz(ARP[i]));
            if i % 8 == 4 { Self::set_noise(&mut self.music_apu, 7, 5, false); }
            else if i % 2 == 0 { Self::set_noise(&mut self.music_apu, 3, 1, false); }
            else { Self::set_noise(&mut self.music_apu, 0, 0, false); }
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
        // Always silence all 4 SFX APU channels first so no previous SFX (like Triangle
        // from ChargeRelease or Pulse 2 from ItemGet) can ever stay stuck ringing!
        self.sfx_apu.write_reg(0x4000, 0x30);
        self.sfx_apu.write_reg(0x4004, 0x30);
        self.sfx_apu.write_reg(0x4008, 0x00);
        self.sfx_apu.write_reg(0x400C, 0x30);

        let Some(mut s) = self.active_sfx else {
            return;
        };
        let f = s.frame as f64;
        let t = f / (s.duration.max(1) as f64);
        match s.kind {
            Sfx::Jump => {
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 9, 240.0 + t * 420.0);
                Self::set_noise(&mut self.sfx_apu, 0, 0, false);
            }
            Sfx::Cast => {
                // Classic snappy pew! (homage to Mega Buster!)
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 0, (10.0 * (1.0 - t * 0.4)) as u8, 1320.0 - t * 880.0);
                Self::set_noise(&mut self.sfx_apu, 0, 0, false);
            }
            Sfx::ChargeRelease => {
                let hz = 480.0 + (1.0 - t) * 520.0;
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 12, hz);
                Self::set_tri(&mut self.sfx_apu, hz * 0.5);
                Self::set_noise(&mut self.sfx_apu, (10.0 * (1.0 - t)) as u8, 6, false);
            }
            Sfx::Hit => {
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 2, 10, 520.0 - t * 240.0);
                Self::set_noise(&mut self.sfx_apu, (6.0 * (1.0 - t)) as u8, 3, false);
            }
            Sfx::Deflect => {
                // Crisp metallic ping! (homage to Metool/shield dink!)
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 0, 10, if s.frame < 2 { 1760.0 } else { 2340.0 });
                Self::set_noise(&mut self.sfx_apu, 0, 0, false);
            }
            Sfx::Kill => {
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 2, 11, 340.0 - t * 220.0);
                Self::set_noise(&mut self.sfx_apu, (12.0 * (1.0 - t)) as u8, 8, false);
            }
            Sfx::Dash => {
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 0, 7, 740.0 - t * 420.0);
                Self::set_noise(&mut self.sfx_apu, (9.0 * (1.0 - t)) as u8, 3, false);
            }
            Sfx::DoorOpen => {
                let note = if s.frame < 7 { 62 } else { 69 };
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 9, Self::midi_hz(note));
                Self::set_noise(&mut self.sfx_apu, 4, 6, false);
            }
            Sfx::ItemGet => {
                let notes = [74, 78, 81, 86];
                let idx = ((s.frame as usize) / 6).min(notes.len() - 1);
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 11, Self::midi_hz(notes[idx]));
                Self::set_pulse(&mut self.sfx_apu, 0x4004, 2, 7, Self::midi_hz(notes[idx] - 12));
                Self::set_tri(&mut self.sfx_apu, Self::midi_hz(notes[idx] - 24));
            }
            Sfx::Pickup => {
                let note = if s.frame < 4 { 79 } else { 86 };
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 9, Self::midi_hz(note));
            }
            Sfx::Hurt => {
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 2, 12, 180.0 - t * 90.0);
                Self::set_noise(&mut self.sfx_apu, (12.0 * (1.0 - t * 0.6)) as u8, 10, false);
            }
            Sfx::Death => {
                let notes = [74, 70, 67, 62, 57, 50];
                let idx = ((s.frame as usize) / 7).min(notes.len() - 1);
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 2, (11.0 * (1.0 - t * 0.6)) as u8, Self::midi_hz(notes[idx]));
                Self::set_tri(&mut self.sfx_apu, Self::midi_hz(notes[idx] - 12));
                Self::set_noise(&mut self.sfx_apu, if s.frame < 10 { 8 } else { 0 }, 5, false);
            }
            Sfx::BossWin => {
                let notes = [74, 78, 81, 86, 88, 90, 93];
                let idx = ((s.frame as usize) / 7).min(notes.len() - 1);
                Self::set_pulse(&mut self.sfx_apu, 0x4000, 1, 11, Self::midi_hz(notes[idx]));
                Self::set_pulse(&mut self.sfx_apu, 0x4004, 2, 8, Self::midi_hz(notes[idx] - 5));
                Self::set_tri(&mut self.sfx_apu, Self::midi_hz(notes[idx] - 24));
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
