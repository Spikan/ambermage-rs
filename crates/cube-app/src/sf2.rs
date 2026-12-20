//! Optional pure-Rust SoundFont (`.sf2`) synthesizer via `rustysynth` (MIT).
//! Loads `soundfonts/GeneralUser_GS.sf2` (or any `.sf2` placed in `soundfonts/`) for real
//! sampled Church Organ, Tubular Bells, String Ensemble, Music Box, Harpsichord & Drums!

use std::fs::File;
use std::sync::Arc;

use cube_engine::MidiEvent;
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

pub struct Sf2Synth {
    synth: Synthesizer,
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Sf2Synth {
    pub fn try_load(path: &str, sample_rate: u32) -> Option<Self> {
        let mut f = File::open(path).ok()?;
        let sf = Arc::new(SoundFont::new(&mut f).ok()?);
        let mut settings = SynthesizerSettings::new(sample_rate as i32);
        settings.enable_reverb_and_chorus = true;
        let synth = Synthesizer::new(&sf, &settings).ok()?;
        println!("Audio: loaded SoundFont {path} ({sample_rate} Hz)");
        Some(Self {
            synth,
            left: Vec::with_capacity(1024),
            right: Vec::with_capacity(1024),
        })
    }

    pub fn render_and_mix(&mut self, events: &[MidiEvent], dst: &mut [i16]) {
        for ev in events {
            match *ev {
                MidiEvent::Program { ch, program } => {
                    self.synth.process_midi_message(ch as i32, 0xC0, program as i32, 0);
                }
                MidiEvent::NoteOn { ch, key, vel, .. } => {
                    self.synth.note_on(ch as i32, key as i32, vel as i32);
                }
                MidiEvent::NoteOff { ch, key } => {
                    self.synth.note_off(ch as i32, key as i32);
                }
            }
        }
        let n_frames = dst.len() / 2;
        self.left.resize(n_frames, 0.0);
        self.right.resize(n_frames, 0.0);
        self.synth.render(&mut self.left, &mut self.right);
        for i in 0..n_frames {
            let o = i * 2;
            let l = (self.left[i] * 0.72).clamp(-1.0, 1.0);
            let r = (self.right[i] * 0.72).clamp(-1.0, 1.0);
            dst[o] = (dst[o] as i32 + (l * 32767.0) as i32).clamp(-32767, 32767) as i16;
            dst[o + 1] = (dst[o + 1] as i32 + (r * 32767.0) as i32).clamp(-32767, 32767) as i16;
        }
    }
}
