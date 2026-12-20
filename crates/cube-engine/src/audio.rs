//! 16-bit Sega Genesis / YM2612-style stereo FM audio engine with 5 distinct gothic floor
//! tracks + Boss remix, 16-voice polyphonic SFX, filtered noise foley, and cathedral plate echo.

use crate::fm::{FmPatch, FmSynth};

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

#[derive(Clone, Copy)]
struct SeqEvent {
    patch: FmPatch,
    freq: f32,
    dur: f32,
    vol: f32,
    pan: f32,
    delay_frames: u16,
}

pub struct ChiptuneEngine {
    fm: FmSynth,
    step_tick: u32,
    step_idx: usize,
    seq_queue: Vec<SeqEvent>,
    pub music_enabled: bool,
    pub stereo_warm: bool,
    pub sample_rate: u32,
}

impl ChiptuneEngine {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        Self {
            fm: FmSynth::new(sr),
            step_tick: 0,
            step_idx: 0,
            seq_queue: Vec::with_capacity(16),
            music_enabled: true,
            stereo_warm: true,
            sample_rate: sr,
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        self.sample_rate = s;
        self.fm.set_sample_rate(s);
    }

    #[inline]
    fn midi_hz(note: i32) -> f32 {
        440.0 * 2.0f32.powf((note - 69) as f32 / 12.0)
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

    fn trigger_param(&mut self, kind: Sfx, param: u8) {
        match kind {
            Sfx::Jump => {
                self.fm.spawn(FmPatch::Jump, 220.0, 0.16, 0.34, 0.0);
            }
            Sfx::Land => {
                self.fm.spawn(FmPatch::Land, 88.0, 0.11, 0.32, 0.0);
            }
            Sfx::Skate => {
                self.fm.spawn(FmPatch::Skate, 980.0, 0.12, 0.22, -0.1);
            }
            Sfx::Dash => {
                self.fm.spawn(FmPatch::Dash, 180.0, 0.19, 0.42, 0.0);
            }
            Sfx::Deflect => {
                self.fm.spawn(FmPatch::Deflect, 1175.0, 0.28, 0.36, 0.15);
            }
            Sfx::SpikesOut => {
                self.fm.spawn(FmPatch::SpikesOut, 740.0, 0.22, 0.34, 0.0);
            }
            Sfx::Kill => {
                self.fm.spawn(FmPatch::Kill, 160.0, 0.28, 0.50, 0.0);
                self.fm.spawn(FmPatch::Shatter, 587.3, 0.20, 0.18, 0.2);
            }
            Sfx::Shatter => {
                self.fm.spawn(FmPatch::Shatter, 523.3, 0.44, 0.48, 0.0);
                self.fm.spawn(FmPatch::Bell, 880.0, 0.42, 0.16, -0.25);
            }
            Sfx::Hurt => {
                self.fm.spawn(FmPatch::Hurt, 130.0, 0.32, 0.50, 0.0);
            }
            Sfx::Pickup => {
                self.fm.spawn(FmPatch::Pickup, Self::midi_hz(83), 0.22, 0.28, 0.1);
            }
            Sfx::UiMove => {
                self.fm.spawn(FmPatch::UiMove, 660.0, 0.055, 0.18, 0.0);
            }
            Sfx::UiConfirm => {
                self.fm.spawn(FmPatch::UiConfirm, 659.3, 0.22, 0.28, 0.0);
            }
            Sfx::UiCancel => {
                self.fm.spawn(FmPatch::UiCancel, 415.3, 0.16, 0.24, 0.0);
            }
            Sfx::VoiceMid => {
                self.fm.spawn(FmPatch::Voice { rising: false }, 392.0, 0.06, 0.16, 0.0);
            }
            Sfx::VoiceUp => {
                self.fm.spawn(FmPatch::Voice { rising: true }, 440.0, 0.10, 0.18, 0.0);
            }
            Sfx::Bounce => {
                // Real ringing 16-bit gothic Tarnished Bell climbing a D-major/pentatonic scale!
                let notes = [69, 71, 74, 76, 78, 81, 83, 86, 88];
                let n = notes[(param as usize).min(notes.len() - 1)];
                let hz = Self::midi_hz(n);
                self.fm.spawn(FmPatch::Bell, hz, 1.15, 0.46, 0.0);
            }
            Sfx::ItemGet => {
                let notes = [74, 78, 81, 86, 90];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: FmPatch::Bell,
                        freq: Self::midi_hz(n),
                        dur: 0.95,
                        vol: 0.28,
                        pan: -0.35 + (i as f32) * 0.18,
                        delay_frames: (i as u16) * 5,
                    });
                }
            }
            Sfx::BossWin => {
                let notes = [62, 69, 74, 78, 81, 86, 90, 93];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: FmPatch::Bell,
                        freq: Self::midi_hz(n),
                        dur: 1.35,
                        vol: 0.30,
                        pan: -0.4 + (i as f32) * 0.12,
                        delay_frames: (i as u16) * 6,
                    });
                }
            }
            Sfx::Death => {
                let notes = [62, 58, 55, 50, 45, 38];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: FmPatch::Bell,
                        freq: Self::midi_hz(n),
                        dur: 1.1,
                        vol: 0.28 * (1.0 - i as f32 * 0.08),
                        pan: if i % 2 == 0 { -0.2 } else { 0.2 },
                        delay_frames: (i as u16) * 7,
                    });
                }
                self.fm.spawn(FmPatch::Shatter, 220.0, 0.55, 0.34, 0.0);
            }
        }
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
        // Advance queued multi-note SFX arpeggios (ItemGet, BossWin, Death)
        let mut i = 0;
        while i < self.seq_queue.len() {
            if self.seq_queue[i].delay_frames == 0 {
                let ev = self.seq_queue.swap_remove(i);
                self.fm.spawn(ev.patch, ev.freq, ev.dur, ev.vol, ev.pan);
            } else {
                self.seq_queue[i].delay_frames -= 1;
                i += 1;
            }
        }

        if self.music_enabled && playing_music {
            self.tick_music(boss_mode, floor);
        }

        let frames = (self.sample_rate as usize) / 60;
        let wet = if self.stereo_warm { 0.28 } else { 0.08 };
        self.fm.render_stereo(frames.max(64), wet)
    }

    fn tick_music(&mut self, boss_mode: bool, floor: u32) {
        let track_id = ((floor.saturating_sub(1)) % 5) as usize;
        let (frames_per_step, bright_lead, has_hat, bass, lead, arp): (
            u32,
            bool,
            bool,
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
            (6, true, true, &B, &L, &A)
        } else {
            match track_id {
                // Zone 1: FROST THRESHOLD — haunting D-minor FM nocturne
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
                    (12, false, false, &B, &L, &A)
                }
                // Zone 2: SUNKEN CRYPT — atmospheric F# minor FM shimmer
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
                    (10, false, false, &B, &L, &A)
                }
                // Zone 3: CLOCKWORK VAULT — sharp staccato A-minor march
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
                    (7, true, true, &B, &L, &A)
                }
                // Zone 4: CINDER SANCTUM — driving C-minor inferno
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
                        56, 60, 63, 60, 56, 60, 63, 68, 55, 59, 62, 59, 55, 59, 62, 67,
                    ];
                    (6, true, true, &B, &L, &A)
                }
                // Zone 5: HIGH SPIRE — regal E-minor nocturnal wind
                _ => {
                    const B: [i32; 32] = [
                        40, 0, 47, 0, 40, 0, 47, 0, 38, 0, 45, 0, 38, 0, 45, 0,
                        36, 0, 43, 0, 36, 0, 43, 0, 35, 0, 42, 0, 35, 0, 47, 0,
                    ];
                    const L: [i32; 32] = [
                        76, 0, 79, 0, 83, 0, 81, 0, 78, 0, 81, 0, 79, 0, 74, 0,
                        72, 0, 76, 0, 79, 0, 76, 0, 74, 0, 71, 0, 74, 0, 76, 0,
                    ];
                    const A: [i32; 32] = [
                        52, 55, 59, 64, 52, 55, 59, 64, 50, 54, 57, 62, 50, 54, 57, 62,
                        48, 52, 55, 60, 48, 52, 55, 60, 47, 51, 54, 59, 47, 51, 54, 59,
                    ];
                    (8, false, false, &B, &L, &A)
                }
            }
        };

        if self.step_tick == 0 {
            let s = self.step_idx & 31;
            let step_sec = (frames_per_step as f32) / 60.0;
            let bn = bass[s];
            if bn > 0 {
                self.fm.spawn(FmPatch::MusicBass, Self::midi_hz(bn), step_sec * 1.9, 0.24, 0.0);
            }
            let ln = lead[s];
            if ln > 0 {
                self.fm.spawn(
                    FmPatch::MusicLead { bright: bright_lead },
                    Self::midi_hz(ln),
                    step_sec * 2.4,
                    0.18,
                    -0.2,
                );
            }
            let an = arp[s];
            if an > 0 {
                self.fm.spawn(
                    FmPatch::MusicArp,
                    Self::midi_hz(an),
                    step_sec * 2.2,
                    0.11,
                    if s % 2 == 0 { 0.35 } else { -0.35 },
                );
            }
            if has_hat && s % 2 == 1 {
                self.fm.spawn(FmPatch::MusicHat, 2400.0, 0.06, 0.14, 0.25);
            }
        }

        self.step_tick += 1;
        if self.step_tick >= frames_per_step {
            self.step_tick = 0;
            self.step_idx = (self.step_idx + 1) & 31;
        }
    }
}
