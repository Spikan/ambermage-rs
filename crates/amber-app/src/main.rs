//! Native Windows desktop runner for Amber Mage (100% original, ROM-free).
//! Crisp 480x270 16:9 pixel canvas, 60 Hz fixed loop, live cpal stereo chiptune audio,
//! PS5 DualSense native HID + gilrs gamepad support, live rewind, and F8 stats overlay.

mod dualsense;
mod gamepad;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use amber_engine::{btn, AmberGame, InputState, SCREEN_H, SCREEN_W};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use gamepad::GamepadManager;
use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};

const MAX_AUDIO_BUFFER_SAMPLES: usize = 16_384;

struct AudioOutput {
    _stream: Option<cpal::Stream>,
    buffer: Arc<Mutex<VecDeque<i16>>>,
    sample_rate: u32,
}

impl AudioOutput {
    fn open() -> Self {
        let buffer = Arc::new(Mutex::new(VecDeque::with_capacity(MAX_AUDIO_BUFFER_SAMPLES)));
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            eprintln!("Audio warning: no output device found, running muted.");
            return Self { _stream: None, buffer, sample_rate: 48_000 };
        };
        let Ok(config) = device.default_output_config() else {
            eprintln!("Audio warning: failed to query output config, running muted.");
            return Self { _stream: None, buffer, sample_rate: 48_000 };
        };

        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let stream_config: cpal::StreamConfig = config.clone().into();
        let buf_cb = Arc::clone(&buffer);
        let err_fn = |err| eprintln!("Audio stream error: {err}");

        let stream_res = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                &stream_config,
                move |out: &mut [f32], _| {
                    let mut q = buf_cb.lock().unwrap();
                    for frame in out.chunks_mut(channels) {
                        let l = q.pop_front().unwrap_or(0) as f32 / 32768.0;
                        let r = q.pop_front().unwrap_or(0) as f32 / 32768.0;
                        if channels >= 2 {
                            frame[0] = l;
                            frame[1] = r;
                            for ch in frame.iter_mut().skip(2) { *ch = 0.5 * (l + r); }
                        } else if channels == 1 {
                            frame[0] = 0.5 * (l + r);
                        }
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                &stream_config,
                move |out: &mut [i16], _| {
                    let mut q = buf_cb.lock().unwrap();
                    for frame in out.chunks_mut(channels) {
                        let l = q.pop_front().unwrap_or(0);
                        let r = q.pop_front().unwrap_or(0);
                        if channels >= 2 {
                            frame[0] = l;
                            frame[1] = r;
                            for ch in frame.iter_mut().skip(2) { *ch = ((l as i32 + r as i32) / 2) as i16; }
                        } else if channels == 1 {
                            frame[0] = ((l as i32 + r as i32) / 2) as i16;
                        }
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::U16 => device.build_output_stream(
                &stream_config,
                move |out: &mut [u16], _| {
                    let mut q = buf_cb.lock().unwrap();
                    for frame in out.chunks_mut(channels) {
                        let l = q.pop_front().unwrap_or(0) as i32;
                        let r = q.pop_front().unwrap_or(0) as i32;
                        if channels >= 2 {
                            frame[0] = (l + 32768) as u16;
                            frame[1] = (r + 32768) as u16;
                            for ch in frame.iter_mut().skip(2) { *ch = ((l + r) / 2 + 32768) as u16; }
                        } else if channels == 1 {
                            frame[0] = ((l + r) / 2 + 32768) as u16;
                        }
                    }
                },
                err_fn,
                None,
            ),
            other => {
                eprintln!("Audio warning: unsupported sample format {other:?}, running muted.");
                return Self { _stream: None, buffer, sample_rate: 48_000 };
            }
        };

        match stream_res {
            Ok(stream) => {
                if let Err(e) = stream.play() {
                    eprintln!("Audio warning: failed to start stream: {e}");
                    Self { _stream: None, buffer, sample_rate }
                } else {
                    println!("Audio: {sample_rate} Hz, {channels} ch ({:?})", config.sample_format());
                    Self { _stream: Some(stream), buffer, sample_rate }
                }
            }
            Err(e) => {
                eprintln!("Audio warning: failed to build stream: {e}");
                Self { _stream: None, buffer, sample_rate }
            }
        }
    }

    fn push_stereo(&self, interleaved: &[i16]) {
        let mut q = self.buffer.lock().unwrap();
        if q.len() + interleaved.len() > MAX_AUDIO_BUFFER_SAMPLES {
            let excess = ((q.len() + interleaved.len()) - MAX_AUDIO_BUFFER_SAMPLES + 1) & !1;
            for _ in 0..excess.min(q.len()) {
                q.pop_front();
            }
        }
        for &s in interleaved {
            q.push_back(s);
        }
    }
}

fn read_keyboard(win: &Window) -> (u8, bool, bool) {
    let mut m = 0u8;
    if win.is_key_down(Key::Left) || win.is_key_down(Key::A) { m |= btn::LEFT; }
    if win.is_key_down(Key::Right) || win.is_key_down(Key::D) { m |= btn::RIGHT; }
    if win.is_key_down(Key::Up) || win.is_key_down(Key::W) { m |= btn::UP; }
    if win.is_key_down(Key::Down) || win.is_key_down(Key::S) { m |= btn::DOWN; }
    if win.is_key_down(Key::Z) || win.is_key_down(Key::Space) { m |= btn::A; }
    if win.is_key_down(Key::X) || win.is_key_down(Key::J) { m |= btn::B; }
    if win.is_key_down(Key::Enter) { m |= btn::START; }
    if win.is_key_down(Key::Tab) || win.is_key_down(Key::P) { m |= btn::SELECT; }
    let dash = win.is_key_down(Key::LeftShift) || win.is_key_down(Key::RightShift) || win.is_key_down(Key::K);
    let spell = win.is_key_down(Key::Q) || win.is_key_down(Key::E);
    (m, dash, spell)
}

const SAVE_FILE: &str = "ambermage_mv_save.txt";

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5B3_1987);

    println!("Amber Mage — Arcane Relics Roguelike (seed {seed:016X})");
    println!("  Arrows/WASD/D-Pad : Move (stop-on-a-dime Mega Man feel!)");
    println!("  Z / Space / Cross : Jump (coyote + buffer + variable height)");
    println!("  X / J / Square    : Cast (hold to charge with Sunfire Core!)");
    println!("  Shift / K / R1    : Arcade Dash (brief i-frames + afterimages)");
    println!("  Q / E / L1        : Solar Nova Active Spell (purges bullets + slows time)");
    println!("  Backspace / L2    : Live Rewind (up to 10s)");
    println!("  F6: Stereo/Mono   | F8: Hitbox & Relic Stats | M: Music | R: New Run");

    let audio = AudioOutput::open();
    let mut game = AmberGame::new(audio.sample_rate, seed);
    if let Ok(saved) = std::fs::read_to_string(SAVE_FILE) {
        game.load_meta(&saved);
    }
    let mut pads = GamepadManager::new();

    let mut win = Window::new(
        "Amber Mage — Arcane Relics",
        SCREEN_W,
        SCREEN_H,
        WindowOptions {
            scale: Scale::X2,
            resize: true,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to open window");
    win.set_target_fps(60);

    let frame_dur = Duration::from_secs_f64(1.0 / 60.0);
    let mut next_frame = Instant::now();
    let mut muted = false;

    while win.is_open() && !win.is_key_down(Key::Escape) && !game.should_quit {
        if win.is_key_pressed(Key::M, KeyRepeat::No) {
            game.audio.music_enabled = !game.audio.music_enabled;
        }
        if win.is_key_pressed(Key::F6, KeyRepeat::No) {
            game.audio.stereo_warm = !game.audio.stereo_warm;
        }
        if win.is_key_pressed(Key::F8, KeyRepeat::No) {
            game.show_debug = !game.show_debug;
        }
        if win.is_key_pressed(Key::F9, KeyRepeat::No) {
            muted = !muted;
        }
        if win.is_key_pressed(Key::R, KeyRepeat::No) {
            let ns = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(seed + 1);
            game.restart(ns, true);
        }

        let (kb_mask, kb_dash, kb_spell) = read_keyboard(&win);
        let pad = pads.poll();
        let rewinding = win.is_key_down(Key::Backspace) || pad.rewind;

        if rewinding {
            game.rewind_frame();
            let biome = game.world.rooms[game.world.cur_room].biome;
            let silence = game.audio.step_frame_stereo_floor(false, false, biome);
            if !muted { audio.push_stereo(&silence); }
        } else {
            let input = InputState { p1: kb_mask | pad.nes_mask, p2: 0 };
            let stereo = game.step_frame(input, kb_dash || pad.weapon_next, kb_spell || pad.weapon_prev);
            if !muted { audio.push_stereo(&stereo); }
        }

        if game.take_meta_dirty() {
            let _ = std::fs::write(SAVE_FILE, game.export_meta());
        }

        game.render();
        let _ = win.update_with_buffer(&game.fb, SCREEN_W, SCREEN_H);

        next_frame += frame_dur;
        let now = Instant::now();
        if next_frame > now {
            std::thread::sleep(next_frame - now);
        } else {
            next_frame = now;
        }
    }
}
