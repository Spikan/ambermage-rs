//! 16-bit Sega Genesis (YM2612 4-operator FM) audio engine with 5 distinct gothic floor
//! tracks + Boss remix, dedicated 6-voice Music + 6-voice SFX banks, and Model 1 analog warmth.

use crate::wav::{WavClip, WavMixer};
use crate::ym2612::{
    Ym2612, YmPatch, PATCH_BRONZE_BELL, PATCH_DARK_PLUCK, PATCH_FM_BRASS, PATCH_FM_THUMP,
    PATCH_GOTHIC_ORGAN, PATCH_SLAP_BASS, PATCH_SOFT_WOOD, PATCH_STEEL_PING, PATCH_WARM_PAD,
    PATCH_WOOD_SMASH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Sfx {
    Jump = 0,
    Skate = 1,
    Deflect = 2,
    Kill = 3,
    Dash = 4,
    ItemGet = 5,
    Pickup = 6,
    Hurt = 7,
    Death = 8,
    BossWin = 9,
    Land = 10,
    UiMove = 11,
    UiConfirm = 12,
    UiCancel = 13,
    Bounce = 14,
    Shatter = 15,
    SpikesOut = 16,
    VoiceMid = 17,
    VoiceUp = 18,
}

pub const SFX_COUNT: usize = 19;

impl Sfx {
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Jump),
            1 => Some(Self::Skate),
            2 => Some(Self::Deflect),
            3 => Some(Self::Kill),
            4 => Some(Self::Dash),
            5 => Some(Self::ItemGet),
            6 => Some(Self::Pickup),
            7 => Some(Self::Hurt),
            8 => Some(Self::Death),
            9 => Some(Self::BossWin),
            10 => Some(Self::Land),
            11 => Some(Self::UiMove),
            12 => Some(Self::UiConfirm),
            13 => Some(Self::UiCancel),
            14 => Some(Self::Bounce),
            15 => Some(Self::Shatter),
            16 => Some(Self::SpikesOut),
            17 => Some(Self::VoiceMid),
            18 => Some(Self::VoiceUp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiEvent {
    Program { ch: u8, program: u8 },
    NoteOn { ch: u8, key: u8, vel: u8, dur_frames: u16 },
    NoteOff { ch: u8, key: u8 },
}

#[derive(Clone, Copy)]
struct ActiveMidiNote {
    ch: u8,
    key: u8,
    frames_left: u16,
}

#[derive(Clone, Copy)]
struct SeqEvent {
    patch: YmPatch,
    start_hz: f32,
    end_hz: f32,
    sweep: f32,
    gate_dur: f32,
    vol: f32,
    pan: i8,
    delay_frames: u16,
}

pub struct ChiptuneEngine {
    ym: Ym2612,
    wavs: WavMixer,
    sfx_wav_map: [Option<usize>; SFX_COUNT],
    midi_out: Vec<MidiEvent>,
    midi_active: Vec<ActiveMidiNote>,
    midi_queue: Vec<(u8, u8, u8, u16, u16)>, // (ch, key, vel, dur_frames, delay_frames)
    midi_presets: [u8; 16],
    step_tick: u32,
    step_idx: usize,
    seq_queue: Vec<SeqEvent>,
    pub external_sf2: bool,
    pub music_enabled: bool,
    pub stereo_warm: bool,
    pub sample_rate: u32,
}

impl ChiptuneEngine {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        Self {
            ym: Ym2612::new(sr),
            wavs: WavMixer::new(),
            sfx_wav_map: [None; SFX_COUNT],
            midi_out: Vec::with_capacity(32),
            midi_active: Vec::with_capacity(24),
            midi_queue: Vec::with_capacity(16),
            midi_presets: [255; 16],
            step_tick: 0,
            step_idx: 0,
            seq_queue: Vec::with_capacity(16),
            external_sf2: false,
            music_enabled: true,
            stereo_warm: true,
            sample_rate: sr,
        }
    }

    /// Drain pending General MIDI events for an external SoundFont synth (`rustysynth`).
    pub fn take_midi_events(&mut self) -> Vec<MidiEvent> {
        std::mem::take(&mut self.midi_out)
    }

    fn emit_midi_program(&mut self, ch: u8, program: u8) {
        if self.external_sf2 && self.midi_presets[ch as usize & 15] != program {
            self.midi_presets[ch as usize & 15] = program;
            self.midi_out.push(MidiEvent::Program { ch, program });
        }
    }

    fn emit_midi_note(&mut self, ch: u8, key: u8, vel: u8, dur_frames: u16) {
        if !self.external_sf2 {
            return;
        }
        // Release any previous note on the exact same (ch, key) cleanly first
        if let Some(pos) = self.midi_active.iter().position(|n| n.ch == ch && n.key == key) {
            self.midi_out.push(MidiEvent::NoteOff { ch, key });
            self.midi_active.swap_remove(pos);
        }
        self.midi_out.push(MidiEvent::NoteOn { ch, key, vel, dur_frames });
        self.midi_active.push(ActiveMidiNote {
            ch,
            key,
            frames_left: dur_frames.max(1),
        });
    }

    /// Override any SFX slot with an uncompressed 16-bit PCM `.wav` file!
    pub fn load_sfx_wav(&mut self, kind: Sfx, bytes: &[u8]) -> bool {
        if let Some(clip) = WavClip::from_bytes(bytes) {
            let id = self.wavs.add_clip(clip);
            self.sfx_wav_map[kind as usize] = Some(id);
            true
        } else {
            false
        }
    }

    pub fn set_sample_rate(&mut self, sr: u32) {
        let s = sr.max(8000);
        self.sample_rate = s;
        self.ym.set_sample_rate(s);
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
        if let Some(clip_id) = self.sfx_wav_map[kind as usize] {
            let vol = match kind {
                Sfx::Skate => 0.34,
                Sfx::Land => 0.44,
                Sfx::Dash => 0.62,
                Sfx::UiMove | Sfx::VoiceMid | Sfx::VoiceUp => 0.40,
                Sfx::Pickup => 0.50,
                _ => 0.72,
            };
            self.wavs.play(clip_id, self.sample_rate, vol);
            return;
        }
        // When GeneralUser GS / SoundFont is active, play REAL sampled GM instruments for bells,
        // chimes, jumps, fanfares, and UI ticks!
        if self.external_sf2 {
            match kind {
                Sfx::Bounce => {
                    // REAL sampled GM Tubular Bell (preset 14), clean single bell slot!
                    let notes = [69u8, 71, 74, 76, 78, 81, 83, 86, 88];
                    let k = notes[(param as usize).min(notes.len() - 1)];
                    self.emit_midi_program(4, 14);
                    self.emit_midi_note(4, k, 104, 38);
                    return;
                }
                Sfx::Jump => {
                    // Springy rising 2-note lift (C4 -> G4) instead of a flat single bonk!
                    self.emit_midi_program(5, 12); // Marimba
                    self.emit_midi_note(5, 60, 58, 3);
                    self.midi_queue.push((5, 67, 68, 5, 2));
                    return;
                }
                Sfx::Pickup => {
                    // Classic bright 2-note coin sparkle (B5 -> E6)!
                    self.emit_midi_program(5, 9); // Glockenspiel
                    self.emit_midi_note(5, 83, 76, 4);
                    self.midi_queue.push((5, 88, 86, 10, 3));
                    return;
                }
                Sfx::UiMove => {
                    self.emit_midi_program(5, 12);
                    self.emit_midi_note(5, 76, 54, 3);
                    return;
                }
                Sfx::UiConfirm => {
                    self.emit_midi_program(5, 10);
                    self.emit_midi_note(5, 74, 72, 6);
                    self.midi_queue.push((5, 81, 76, 12, 3));
                    return;
                }
                Sfx::UiCancel => {
                    self.emit_midi_program(5, 12);
                    self.emit_midi_note(5, 62, 60, 7);
                    return;
                }
                Sfx::ItemGet => {
                    self.emit_midi_program(4, 14);
                    for (i, &k) in [62u8, 66, 69, 74, 78].iter().enumerate() {
                        if i == 0 {
                            self.emit_midi_note(4, k, 88, 28);
                        } else {
                            self.midi_queue.push((4, k, 88, 30, (i as u16) * 4));
                        }
                    }
                    return;
                }
                Sfx::BossWin => {
                    self.emit_midi_program(4, 14);
                    for &k in &[50u8, 57, 62, 66, 69, 74] {
                        self.emit_midi_note(4, k, 90, 56);
                    }
                    return;
                }
                Sfx::VoiceMid => {
                    self.emit_midi_program(5, 12);
                    self.emit_midi_note(5, 62, 42, 2);
                    return;
                }
                Sfx::VoiceUp => {
                    self.emit_midi_program(5, 12);
                    self.emit_midi_note(5, 67, 48, 3);
                    return;
                }
                _ => {}
            }
        }
        match kind {
            Sfx::Jump => {
                // Soft rounded Genesis woody pop-lift (never fatiguing)
                self.ym.play_sfx(PATCH_SOFT_WOOD, 195.0, 390.0, 14.0, 0.08, 0.34, 0, 0.08, 45.0, 0.25);
            }
            Sfx::Land => {
                // Padded stone/ice thud with low weight
                self.ym.play_sfx(PATCH_FM_THUMP, 110.0, 44.0, 22.0, 0.05, 0.32, 0, 0.22, 36.0, 0.14);
            }
            Sfx::Skate => {
                // Subtle low-passed ice-blade brush (no piercing highs)
                self.ym.play_sfx(PATCH_SOFT_WOOD, 320.0, 420.0, 12.0, 0.03, 0.08, 0, 0.55, 22.0, 0.28);
            }
            Sfx::Dash => {
                // Punchy meaty Genesis dash whoom + low body kick
                self.ym.play_sfx(PATCH_FM_THUMP, 165.0, 56.0, 18.0, 0.10, 0.42, 0, 0.45, 16.0, 0.26);
            }
            Sfx::Deflect => {
                // Clean solid steel ring
                self.ym.play_sfx(PATCH_STEEL_PING, 660.0, 660.0, 0.0, 0.10, 0.38, 1, 0.18, 42.0, 0.35);
            }
            Sfx::SpikesOut => {
                // Crisp heavy blade lock-in
                self.ym.play_sfx(PATCH_STEEL_PING, 494.0, 587.0, 24.0, 0.08, 0.32, 0, 0.22, 36.0, 0.30);
            }
            Sfx::Kill => {
                // Level-matched punchy impact + crunch
                self.ym.play_sfx(PATCH_FM_THUMP, 155.0, 42.0, 15.0, 0.12, 0.28, 0, 0.30, 20.0, 0.22);
                self.ym.play_sfx(PATCH_WOOD_SMASH, 118.0, 52.0, 12.0, 0.10, 0.20, 0, 0.22, 18.0, 0.24);
            }
            Sfx::Shatter => {
                // Clean, crisp wooden coffer/crate pop + subtle dry snap (never loud muddy rumble!)
                self.ym.play_sfx(PATCH_SOFT_WOOD, 240.0, 96.0, 22.0, 0.06, 0.24, 0, 0.20, 38.0, 0.28);
                self.ym.play_sfx(PATCH_FM_THUMP, 118.0, 54.0, 26.0, 0.045, 0.14, 0, 0.0, 34.0, 0.18);
            }
            Sfx::Hurt => {
                // Heavy dull bruise hit
                self.ym.play_sfx(PATCH_WOOD_SMASH, 132.0, 56.0, 10.0, 0.16, 0.50, 0, 0.38, 14.0, 0.18);
            }
            Sfx::Pickup => {
                // Crisp classic 2-note coin sparkle (B5 -> E6, short & clean!)
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(83),
                    end_hz: Self::midi_hz(83),
                    sweep: 0.0,
                    gate_dur: 0.035,
                    vol: 0.19,
                    pan: 0,
                    delay_frames: 0,
                });
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(88),
                    end_hz: Self::midi_hz(88),
                    sweep: 0.0,
                    gate_dur: 0.075,
                    vol: 0.22,
                    pan: 0,
                    delay_frames: 3,
                });
            }
            Sfx::UiMove => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 440.0, 440.0, 0.0, 0.025, 0.18, 0, 0.0, 40.0, 0.2);
            }
            Sfx::UiConfirm => {
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(69),
                    end_hz: Self::midi_hz(69),
                    sweep: 0.0,
                    gate_dur: 0.06,
                    vol: 0.24,
                    pan: 0,
                    delay_frames: 0,
                });
                self.seq_queue.push(SeqEvent {
                    patch: PATCH_SOFT_WOOD,
                    start_hz: Self::midi_hz(76),
                    end_hz: Self::midi_hz(76),
                    sweep: 0.0,
                    gate_dur: 0.14,
                    vol: 0.26,
                    pan: 0,
                    delay_frames: 3,
                });
            }
            Sfx::UiCancel => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 392.0, 294.0, 14.0, 0.09, 0.24, 0, 0.0, 40.0, 0.2);
            }
            Sfx::VoiceMid => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 330.0, 355.0, 18.0, 0.03, 0.14, 0, 0.0, 40.0, 0.2);
            }
            Sfx::VoiceUp => {
                self.ym.play_sfx(PATCH_SOFT_WOOD, 370.0, 510.0, 16.0, 0.055, 0.17, 0, 0.0, 40.0, 0.2);
            }
            Sfx::Bounce => {
                // Dedicated single-voice bell slot: rings warmly without stacking into mud!
                let notes = [57, 60, 62, 65, 67, 69, 72, 74, 77];
                let n = notes[(param as usize).min(notes.len() - 1)];
                let hz = Self::midi_hz(n);
                self.ym.play_bell(PATCH_BRONZE_BELL, hz, 0.42, 0.38, 0);
            }
            Sfx::ItemGet => {
                // Warm, clean 3-note wooden chime (D5 -> F#5 -> A5, zero bronze-bell stacking!)
                let notes = [74, 78, 81];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_SOFT_WOOD,
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: if i == 2 { 0.16 } else { 0.08 },
                        vol: 0.21,
                        pan: 0,
                        delay_frames: (i as u16) * 4,
                    });
                }
            }
            Sfx::BossWin => {
                let notes = [50, 57, 62, 66, 69, 74, 78, 81];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: if i < 4 { PATCH_FM_BRASS } else { PATCH_BRONZE_BELL },
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: 0.50,
                        vol: 0.28,
                        pan: if i % 2 == 0 { -1 } else { 1 },
                        delay_frames: (i as u16) * 6,
                    });
                }
            }
            Sfx::Death => {
                let notes = [62, 58, 55, 50, 45, 38];
                for (i, &n) in notes.iter().enumerate() {
                    self.seq_queue.push(SeqEvent {
                        patch: PATCH_GOTHIC_ORGAN,
                        start_hz: Self::midi_hz(n),
                        end_hz: Self::midi_hz(n),
                        sweep: 0.0,
                        gate_dur: 0.35,
                        vol: 0.28 * (1.0 - i as f32 * 0.08),
                        pan: 0,
                        delay_frames: (i as u16) * 7,
                    });
                }
                self.ym.play_sfx(PATCH_WOOD_SMASH, 110.0, 40.0, 9.0, 0.24, 0.34, 0, 0.25, 14.0, 0.16);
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
        let mut i = 0;
        while i < self.seq_queue.len() {
            if self.seq_queue[i].delay_frames == 0 {
                let ev = self.seq_queue.swap_remove(i);
                self.ym.play_sfx(
                    ev.patch,
                    ev.start_hz,
                    ev.end_hz,
                    ev.sweep,
                    ev.gate_dur,
                    ev.vol,
                    ev.pan,
                    0.0,
                    30.0,
                    0.2,
                );
            } else {
                self.seq_queue[i].delay_frames -= 1;
                i += 1;
            }
        }

        // Expire finished SoundFont MIDI notes & fire staggered arpeggio events
        if self.external_sf2 {
            let mut k = 0;
            while k < self.midi_queue.len() {
                if self.midi_queue[k].4 == 0 {
                    let (ch, key, vel, dur, _) = self.midi_queue.swap_remove(k);
                    self.emit_midi_note(ch, key, vel, dur);
                } else {
                    self.midi_queue[k].4 -= 1;
                    k += 1;
                }
            }
            let mut j = 0;
            while j < self.midi_active.len() {
                if self.midi_active[j].frames_left <= 1 {
                    let n = self.midi_active.swap_remove(j);
                    self.midi_out.push(MidiEvent::NoteOff { ch: n.ch, key: n.key });
                } else {
                    self.midi_active[j].frames_left -= 1;
                    j += 1;
                }
            }
        }

        if self.music_enabled && playing_music {
            self.tick_music(boss_mode, floor);
        }

        let frames = (self.sample_rate as usize) / 60;
        let mut out = if self.external_sf2 {
            vec![0i16; frames.max(64) * 2]
        } else {
            self.ym.render_stereo(frames.max(64), self.stereo_warm)
        };
        self.wavs.mix_into(&mut out);
        out
    }

    fn tick_music(&mut self, boss_mode: bool, floor: u32) {
        let track_id = ((floor.saturating_sub(1)) % 5) as usize;
        let (frames_per_step, lead_patch, has_drums, bass, lead, arp): (
            u32,
            YmPatch,
            bool,
            &[i32; 32],
            &[i32; 32],
            &[i32; 32],
        ) = if boss_mode {
            const B: [i32; 32] = [
                38, 38, 38, 0, 41, 41, 43, 45, 38, 38, 38, 0, 36, 36, 33, 33,
                34, 34, 34, 0, 38, 38, 41, 38, 33, 33, 36, 36, 40, 38, 36, 33,
            ];
            const L: [i32; 32] = [
                62, 62, 65, 69, 70, 69, 65, 62, 60, 60, 64, 67, 69, 67, 64, 60,
                58, 58, 62, 65, 67, 65, 62, 58, 57, 60, 62, 64, 65, 64, 62, 60,
            ];
            const A: [i32; 32] = [
                50, 53, 57, 62, 50, 53, 57, 62, 48, 52, 55, 60, 48, 52, 55, 60,
                46, 50, 53, 58, 46, 50, 53, 58, 45, 48, 52, 57, 45, 48, 52, 57,
            ];
            (6, PATCH_FM_BRASS, true, &B, &L, &A)
        } else {
            match track_id {
                // Zone 1: FROST THRESHOLD — warm heavy D-minor gothic organ & slap bass
                0 => {
                    const B: [i32; 32] = [
                        38, 0, 0, 0, 45, 0, 0, 0, 41, 0, 0, 0, 36, 0, 0, 0,
                        38, 0, 0, 0, 43, 0, 0, 0, 34, 0, 0, 0, 33, 0, 0, 0,
                    ];
                    const L: [i32; 32] = [
                        62, 0, 0, 65, 0, 0, 64, 0, 62, 0, 0, 0, 57, 0, 0, 0,
                        60, 0, 0, 62, 0, 0, 57, 0, 55, 0, 0, 57, 0, 0, 0, 0,
                    ];
                    const A: [i32; 32] = [
                        50, 0, 57, 0, 53, 0, 57, 0, 48, 0, 53, 0, 45, 0, 52, 0,
                        46, 0, 53, 0, 50, 0, 55, 0, 43, 0, 50, 0, 45, 0, 49, 0,
                    ];
                    (12, PATCH_GOTHIC_ORGAN, false, &B, &L, &A)
                }
                // Zone 2: SUNKEN CRYPT — brooding F# minor FM organ
                1 => {
                    const B: [i32; 32] = [
                        30, 0, 0, 30, 0, 37, 0, 33, 28, 0, 0, 28, 0, 35, 0, 32,
                        26, 0, 0, 26, 0, 33, 0, 30, 25, 0, 30, 0, 32, 0, 37, 0,
                    ];
                    const L: [i32; 32] = [
                        54, 0, 61, 0, 66, 0, 64, 0, 61, 0, 57, 0, 59, 0, 56, 0,
                        57, 0, 61, 0, 64, 0, 62, 0, 61, 0, 57, 56, 54, 0, 0, 0,
                    ];
                    const A: [i32; 32] = [
                        42, 45, 49, 54, 42, 49, 54, 49, 40, 44, 47, 52, 40, 47, 52, 47,
                        38, 42, 45, 50, 38, 45, 50, 45, 37, 41, 44, 49, 37, 44, 49, 44,
                    ];
                    (10, PATCH_GOTHIC_ORGAN, false, &B, &L, &A)
                }
                // Zone 3: CLOCKWORK VAULT — punchy A-minor brass march
                2 => {
                    const B: [i32; 32] = [
                        33, 0, 45, 0, 33, 0, 43, 0, 31, 0, 43, 0, 31, 0, 40, 0,
                        29, 0, 41, 0, 29, 0, 40, 0, 28, 0, 40, 0, 35, 0, 28, 0,
                    ];
                    const L: [i32; 32] = [
                        57, 60, 64, 0, 62, 60, 59, 0, 55, 59, 62, 0, 60, 59, 57, 0,
                        53, 57, 60, 0, 64, 60, 57, 0, 59, 0, 62, 0, 64, 62, 60, 59,
                    ];
                    const A: [i32; 32] = [
                        45, 48, 52, 48, 45, 52, 48, 52, 43, 47, 50, 47, 43, 50, 47, 50,
                        41, 45, 48, 45, 41, 48, 45, 48, 40, 44, 47, 44, 40, 47, 44, 47,
                    ];
                    (7, PATCH_FM_BRASS, true, &B, &L, &A)
                }
                // Zone 4: CINDER SANCTUM — heavy driving C-minor Genesis groove
                3 => {
                    const B: [i32; 32] = [
                        36, 36, 36, 36, 39, 39, 38, 36, 34, 34, 34, 34, 38, 36, 34, 31,
                        32, 32, 32, 32, 36, 36, 34, 32, 31, 31, 34, 31, 35, 35, 36, 0,
                    ];
                    const L: [i32; 32] = [
                        60, 0, 63, 62, 60, 0, 67, 0, 65, 0, 63, 62, 58, 0, 62, 0,
                        63, 0, 67, 65, 63, 0, 60, 0, 62, 63, 62, 60, 59, 0, 62, 0,
                    ];
                    const A: [i32; 32] = [
                        48, 51, 55, 51, 48, 51, 55, 60, 46, 50, 53, 50, 46, 50, 53, 58,
                        44, 48, 51, 48, 44, 48, 51, 56, 43, 47, 50, 47, 43, 47, 50, 55,
                    ];
                    (6, PATCH_FM_BRASS, true, &B, &L, &A)
                }
                // Zone 5: HIGH SPIRE — regal E-minor nocturnal organ
                _ => {
                    const B: [i32; 32] = [
                        28, 0, 35, 0, 28, 0, 35, 0, 26, 0, 33, 0, 26, 0, 33, 0,
                        24, 0, 31, 0, 24, 0, 31, 0, 23, 0, 30, 0, 23, 0, 35, 0,
                    ];
                    const L: [i32; 32] = [
                        64, 0, 67, 0, 71, 0, 69, 0, 66, 0, 69, 0, 67, 0, 62, 0,
                        60, 0, 64, 0, 67, 0, 64, 0, 62, 0, 59, 0, 62, 0, 64, 0,
                    ];
                    const A: [i32; 32] = [
                        40, 43, 47, 52, 40, 43, 47, 52, 38, 42, 45, 50, 38, 42, 45, 50,
                        36, 40, 43, 48, 36, 40, 43, 48, 35, 39, 42, 47, 35, 39, 42, 47,
                    ];
                    (8, PATCH_GOTHIC_ORGAN, false, &B, &L, &A)
                }
            }
        };

        if self.step_tick == 0 {
            let s = self.step_idx & 31;
            let step_sec = (frames_per_step as f32) / 60.0;

            if self.external_sf2 {
                let (lead_prog, arp_prog) = match (boss_mode, track_id) {
                    (true, _) | (false, 3) => (61u8, 6u8), // Brass Section + Harpsichord
                    (false, 2) => (61u8, 6u8),             // Clockwork Brass + Harpsichord
                    _ => (19u8, 10u8),                     // Church Organ + Music Box!
                };
                self.emit_midi_program(0, 33); // Fingered Bass
                self.emit_midi_program(1, lead_prog);
                self.emit_midi_program(2, arp_prog);
                self.emit_midi_program(3, 48); // String Ensemble 1 (lush SNES/Undertale pad!)
                if bass[s] > 0 {
                    self.emit_midi_note(0, bass[s] as u8, 60, (frames_per_step as u16) * 2);
                }
                if lead[s] > 0 {
                    self.emit_midi_note(1, lead[s] as u8, 52, (frames_per_step as u16) * 2);
                }
                if arp[s] > 0 {
                    self.emit_midi_note(2, arp[s] as u8, 36, frames_per_step as u16);
                }
                if s % 8 == 0 && bass[s] > 0 {
                    self.emit_midi_note(3, (bass[s] + 12) as u8, 34, (frames_per_step as u16) * 8);
                    self.emit_midi_note(3, (bass[s] + 19) as u8, 28, (frames_per_step as u16) * 8);
                }
                if has_drums {
                    if s % 4 == 0 {
                        self.emit_midi_note(9, 36, 62, 4); // Kick
                    } else if s % 4 == 2 {
                        self.emit_midi_note(9, 38, 50, 4); // Snare
                    } else {
                        self.emit_midi_note(9, 42, 30, 2); // Closed Hat
                    }
                }
            } else {
            // Channel 0: Heavy Genesis Slap/Synth Bass (centered)
            if bass[s] > 0 {
                self.ym.note_on(
                    0,
                    PATCH_SLAP_BASS,
                    Self::midi_hz(bass[s]),
                    Self::midi_hz(bass[s]),
                    0.0,
                    step_sec * 1.4,
                    0.26,
                    0,
                    0.0,
                    30.0,
                    0.2,
                );
            }
            // Channel 1: Warm Gothic Organ / Brass Lead (slightly left)
            if lead[s] > 0 {
                self.ym.note_on(
                    1,
                    lead_patch,
                    Self::midi_hz(lead[s]),
                    Self::midi_hz(lead[s]),
                    0.0,
                    step_sec * 1.8,
                    0.19,
                    -1,
                    0.0,
                    30.0,
                    0.2,
                );
            }
            // Channel 2: Dark Muted Harpsichord/Lute Pluck (alternating stereo)
            if arp[s] > 0 {
                self.ym.note_on(
                    2,
                    PATCH_DARK_PLUCK,
                    Self::midi_hz(arp[s]),
                    Self::midi_hz(arp[s]),
                    0.0,
                    step_sec * 0.9,
                    0.13,
                    if s % 2 == 0 { 1 } else { -1 },
                    0.0,
                    30.0,
                    0.2,
                );
            }
            // Channel 5: Lush Genesis FM string/pad chord swell (held every 8 steps!)
            if s % 8 == 0 && bass[s] > 0 {
                let pad_note = bass[s] + 12;
                self.ym.note_on(
                    5,
                    PATCH_WARM_PAD,
                    Self::midi_hz(pad_note),
                    Self::midi_hz(pad_note),
                    0.0,
                    step_sec * 7.8,
                    0.16,
                    0,
                    0.0,
                    20.0,
                    0.2,
                );
            }
            // Channels 3 & 4: Classic chunky Genesis FM Kick & Snare on action zones
            if has_drums {
                if s % 4 == 0 {
                    self.ym.note_on(3, PATCH_FM_THUMP, 130.0, 44.0, 22.0, 0.08, 0.24, 0, 0.14, 34.0, 0.18);
                } else if s % 4 == 2 {
                    self.ym.note_on(4, PATCH_WOOD_SMASH, 190.0, 88.0, 14.0, 0.06, 0.16, 1, 0.48, 28.0, 0.30);
                }
            }
            }
        }

        self.step_tick += 1;
        if self.step_tick >= frames_per_step {
            self.step_tick = 0;
            self.step_idx = (self.step_idx + 1) & 31;
        }
    }
}
