//! Tiny zero-dependency PCM `.wav` decoder & polyphonic stereo mixer.
//! Supports uncompressed 16-bit PCM mono or stereo WAV files at any sample rate.

#[derive(Clone)]
pub struct WavClip {
    /// Interleaved stereo samples in `-1.0..=1.0`.
    samples: Vec<f32>,
    sample_rate: u32,
}

impl WavClip {
    /// Parse an uncompressed 16-bit PCM `.wav` byte slice.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return None;
        }
        let mut pos = 12usize;
        let mut channels = 0u16;
        let mut sample_rate = 0u32;
        let mut bits_per_sample = 0u16;
        let mut data: Option<&[u8]> = None;

        while pos + 8 <= bytes.len() {
            let id = &bytes[pos..pos + 4];
            let sz = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
            let body_start = pos + 8;
            let body_end = body_start.saturating_add(sz).min(bytes.len());
            let body = &bytes[body_start..body_end];
            if id == b"fmt " && body.len() >= 16 {
                let fmt = u16::from_le_bytes([body[0], body[1]]);
                if fmt != 1 {
                    return None; // Only uncompressed PCM
                }
                channels = u16::from_le_bytes([body[2], body[3]]);
                sample_rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
                bits_per_sample = u16::from_le_bytes([body[14], body[15]]);
            } else if id == b"data" {
                data = Some(body);
            }
            pos = body_end + (sz & 1);
        }

        let raw = data?;
        if (channels != 1 && channels != 2) || bits_per_sample != 16 || sample_rate == 0 {
            return None;
        }
        let frame_bytes = (channels as usize) * 2;
        let n_frames = raw.len() / frame_bytes;
        let mut samples = Vec::with_capacity(n_frames * 2);
        for i in 0..n_frames {
            let o = i * frame_bytes;
            let l = i16::from_le_bytes([raw[o], raw[o + 1]]) as f32 / 32768.0;
            let r = if channels == 2 {
                i16::from_le_bytes([raw[o + 2], raw[o + 3]]) as f32 / 32768.0
            } else {
                l
            };
            samples.push(l);
            samples.push(r);
        }
        Some(Self {
            samples,
            sample_rate,
        })
    }

    pub fn frames(&self) -> usize {
        self.samples.len() / 2
    }
}

#[derive(Clone)]
struct ActiveWav {
    clip: usize,
    pos: f64,
    step: f64,
    vol: f32,
}

pub struct WavMixer {
    clips: Vec<WavClip>,
    active: Vec<ActiveWav>,
}

impl Default for WavMixer {
    fn default() -> Self {
        Self::new()
    }
}

impl WavMixer {
    pub fn new() -> Self {
        Self {
            clips: Vec::new(),
            active: Vec::new(),
        }
    }

    pub fn add_clip(&mut self, clip: WavClip) -> usize {
        let id = self.clips.len();
        self.clips.push(clip);
        id
    }

    pub fn replace_clip(&mut self, id: usize, clip: WavClip) {
        if let Some(slot) = self.clips.get_mut(id) {
            *slot = clip;
        }
    }

    pub fn play(&mut self, clip_id: usize, target_sr: u32, vol: f32) {
        if let Some(c) = self.clips.get(clip_id) {
            if self.active.len() >= 12 {
                self.active.remove(0);
            }
            let step = c.sample_rate as f64 / target_sr.max(8000) as f64;
            self.active.push(ActiveWav {
                clip: clip_id,
                pos: 0.0,
                step,
                vol,
            });
        }
    }

    /// Mix all active WAV voices directly into an interleaved stereo `i16` buffer.
    pub fn mix_into(&mut self, dst: &mut [i16]) {
        if self.active.is_empty() {
            return;
        }
        let n_frames = dst.len() / 2;
        for f in 0..n_frames {
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            let mut i = 0;
            while i < self.active.len() {
                let v = &mut self.active[i];
                let clip = &self.clips[v.clip];
                let idx = v.pos as usize;
                let total = clip.frames();
                if idx >= total {
                    self.active.swap_remove(i);
                    continue;
                }
                let frac = (v.pos - idx as f64) as f32;
                let i0 = idx * 2;
                let (l0, r0) = (clip.samples[i0], clip.samples[i0 + 1]);
                let (l1, r1) = if idx + 1 < total {
                    (clip.samples[i0 + 2], clip.samples[i0 + 3])
                } else {
                    (0.0, 0.0)
                };
                l += (l0 + (l1 - l0) * frac) * v.vol;
                r += (r0 + (r1 - r0) * frac) * v.vol;
                v.pos += v.step;
                i += 1;
            }
            let o = f * 2;
            dst[o] = (dst[o] as i32 + (l * 32767.0) as i32).clamp(-32767, 32767) as i16;
            dst[o + 1] = (dst[o + 1] as i32 + (r * 32767.0) as i32).clamp(-32767, 32767) as i16;
        }
    }
}
