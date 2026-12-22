//! Native Windows desktop runner for THE CUBE (`960×540` 16:9 illustrated gothic canvas,
//! 60 Hz fixed loop, live cpal stereo chiptune audio, PS5 DualSense HID + gilrs gamepad,
//! Hold Slick (L2/Shift), Dash/Launch (R2/X), and 360° mouse/stick aim).

mod dualsense;
mod gamepad;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cube_engine::{btn, CubeGame, InputDevice, InputState, SpriteKey, SCREEN_H, SCREEN_W};
use gamepad::GamepadManager;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Scale, Window, WindowOptions};

const MAX_AUDIO_BUFFER_SAMPLES: usize = 16_384;
const SAVE_FILE: &str = "the_cube_save.txt";

struct AudioOutput {
    _stream: Option<cpal::Stream>,
    buffer: Arc<Mutex<VecDeque<i16>>>,
    sample_rate: u32,
}

impl AudioOutput {
    fn open() -> Self {
        let buffer = Arc::new(Mutex::new(VecDeque::from(vec![0i16; 6144])));
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            eprintln!("Audio warning: no output device found, running muted.");
            return Self {
                _stream: None,
                buffer,
                sample_rate: 48_000,
            };
        };
        let Ok(config) = device.default_output_config() else {
            eprintln!("Audio warning: failed to query output config, running muted.");
            return Self {
                _stream: None,
                buffer,
                sample_rate: 48_000,
            };
        };

        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let stream_config: cpal::StreamConfig = config.clone().into();
        let buf_cb = Arc::clone(&buffer);
        let err_fn = |err| eprintln!("Audio stream error: {err}");

        let stream_res = match config.sample_format() {
            cpal::SampleFormat::F32 => {
                let mut pl = 0.0f32;
                let mut pr = 0.0f32;
                device.build_output_stream(
                    &stream_config,
                    move |out: &mut [f32], _| {
                        let mut q = buf_cb.lock().unwrap();
                        for frame in out.chunks_mut(channels) {
                            let (l, r) = if q.len() >= 2 {
                                let lv = q.pop_front().unwrap() as f32 / 32768.0;
                                let rv = q.pop_front().unwrap() as f32 / 32768.0;
                                pl = lv;
                                pr = rv;
                                (lv, rv)
                            } else {
                                pl *= 0.992;
                                pr *= 0.992;
                                (pl, pr)
                            };
                            if channels >= 2 {
                                frame[0] = l;
                                frame[1] = r;
                                for ch in frame.iter_mut().skip(2) {
                                    *ch = 0.5 * (l + r);
                                }
                            } else if channels == 1 {
                                frame[0] = 0.5 * (l + r);
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::I16 => {
                let mut pl = 0i32;
                let mut pr = 0i32;
                device.build_output_stream(
                    &stream_config,
                    move |out: &mut [i16], _| {
                        let mut q = buf_cb.lock().unwrap();
                        for frame in out.chunks_mut(channels) {
                            let (l, r) = if q.len() >= 2 {
                                let lv = q.pop_front().unwrap() as i32;
                                let rv = q.pop_front().unwrap() as i32;
                                pl = lv;
                                pr = rv;
                                (lv, rv)
                            } else {
                                pl = (pl * 992) / 1000;
                                pr = (pr * 992) / 1000;
                                (pl, pr)
                            };
                            if channels >= 2 {
                                frame[0] = l as i16;
                                frame[1] = r as i16;
                                for ch in frame.iter_mut().skip(2) {
                                    *ch = ((l + r) / 2) as i16;
                                }
                            } else if channels == 1 {
                                frame[0] = ((l + r) / 2) as i16;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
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
                            for ch in frame.iter_mut().skip(2) {
                                *ch = ((l + r) / 2 + 32768) as u16;
                            }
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
                return Self {
                    _stream: None,
                    buffer,
                    sample_rate: 48_000,
                };
            }
        };

        match stream_res {
            Ok(stream) => {
                if let Err(e) = stream.play() {
                    eprintln!("Audio warning: failed to start stream: {e}");
                    Self {
                        _stream: None,
                        buffer,
                        sample_rate,
                    }
                } else {
                    println!(
                        "Audio: {sample_rate} Hz, {channels} ch ({:?})",
                        config.sample_format()
                    );
                    Self {
                        _stream: Some(stream),
                        buffer,
                        sample_rate,
                    }
                }
            }
            Err(e) => {
                eprintln!("Audio warning: failed to build stream: {e}");
                Self {
                    _stream: None,
                    buffer,
                    sample_rate,
                }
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

fn read_keyboard(win: &Window) -> (u16, bool, bool) {
    let mut m = 0u16;
    if win.is_key_down(Key::Left) || win.is_key_down(Key::A) {
        m |= btn::LEFT;
    }
    if win.is_key_down(Key::Right) || win.is_key_down(Key::D) {
        m |= btn::RIGHT;
    }
    if win.is_key_down(Key::Up) || win.is_key_down(Key::W) {
        m |= btn::UP;
    }
    if win.is_key_down(Key::Down) || win.is_key_down(Key::S) {
        m |= btn::DOWN;
    }
    if win.is_key_down(Key::Z) || win.is_key_down(Key::Space) {
        m |= btn::JUMP;
    }
    if win.is_key_down(Key::X) || win.is_key_down(Key::J) {
        m |= btn::SLIDE;
    }
    if win.is_key_down(Key::Enter) {
        m |= btn::PAUSE;
    }
    if win.is_key_down(Key::Escape) {
        m |= btn::ESCAPE;
    }
    if win.is_key_down(Key::Tab) || win.is_key_down(Key::P) {
        m |= btn::MAP;
    }
    if win.is_key_down(Key::LeftShift) || win.is_key_down(Key::RightShift) {
        m |= btn::SLICK;
    }
    let slide = win.is_key_down(Key::K);
    let spikes = win.is_key_down(Key::C)
        || win.is_key_down(Key::Q)
        || win.is_key_down(Key::E)
        || win.is_key_down(Key::L);
    (m, slide, spikes)
}

fn load_png_rgba(path: &std::path::Path) -> Option<(usize, usize, Vec<u8>)> {
    let file = std::fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];
    let (w, h) = (info.width as usize, info.height as usize);
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(w * h * 4);
            for ch in raw.chunks_exact(3) {
                out.extend_from_slice(&[ch[0], ch[1], ch[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(w * h * 4);
            for ch in raw.chunks_exact(2) {
                out.extend_from_slice(&[ch[0], ch[0], ch[0], ch[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(w * h * 4);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => return None,
    };
    Some((w, h, rgba))
}

fn resolve_asset_root() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // If running from target/{debug,release}, step up to workspace root when assets exist there
            if dir.join("sfx").exists() || dir.join("levels").exists() {
                return dir.to_path_buf();
            }
            if let Some(parent) = dir.parent().and_then(|p| p.parent()) {
                if parent.join("sfx").exists() || parent.join("levels").exists() {
                    return parent.to_path_buf();
                }
            }
            return dir.to_path_buf();
        }
    }
    std::path::PathBuf::from(".")
}

fn reload_external_assets(game: &mut CubeGame, root: &std::path::Path) -> (usize, usize, usize) {
    // 1. LDtk level overrides (`levels/act1.ldtk`)
    let mut rooms_loaded = 0usize;
    if let Ok(json) = std::fs::read_to_string(root.join("levels/act1.ldtk")) {
        if let Ok(n) = game.load_ldtk_json(&json) {
            rooms_loaded = n;
        }
    }

    // 2. PNG sprite overrides (`assets/sprites/*.png`)
    let sprite_files: &[(&str, SpriteKey)] = &[
        ("assets/sprites/cube.png", SpriteKey::Cube),
        ("assets/sprites/ashton.png", SpriteKey::Ashton),
        ("assets/sprites/merchant.png", SpriteKey::Merchant),
        ("assets/sprites/kiln_warden.png", SpriteKey::KilnWarden),
        ("assets/sprites/ash_husk.png", SpriteKey::AshHusk),
        ("assets/sprites/censer_wisp.png", SpriteKey::CenserWisp),
        ("assets/sprites/shield_acolyte.png", SpriteKey::ShieldAcolyte),
        ("assets/sprites/kiln_brute.png", SpriteKey::KilnBrute),
    ];
    let mut sprites_loaded = 0usize;
    for &(path, key) in sprite_files {
        let full = root.join(path);
        if let Some((w, h, rgba)) = load_png_rgba(&full) {
            if game.sprites.set_rgba(key, w, h, &rgba) {
                sprites_loaded += 1;
            }
        }
    }

    // 3. WAV SFX overrides (`sfx/*.wav`)
    let sfx_files: &[(&str, cube_engine::Sfx)] = &[
        ("sfx/jump.wav", cube_engine::Sfx::Jump),
        ("sfx/land.wav", cube_engine::Sfx::Land),
        ("sfx/skate.wav", cube_engine::Sfx::Skate),
        ("sfx/dash.wav", cube_engine::Sfx::Dash),
        ("sfx/deflect.wav", cube_engine::Sfx::Deflect),
        ("sfx/spikes.wav", cube_engine::Sfx::SpikesOut),
        ("sfx/kill.wav", cube_engine::Sfx::Kill),
        ("sfx/shatter.wav", cube_engine::Sfx::Shatter),
        ("sfx/hurt.wav", cube_engine::Sfx::Hurt),
        ("sfx/pickup.wav", cube_engine::Sfx::Pickup),
        ("sfx/bounce.wav", cube_engine::Sfx::Bounce),
        ("sfx/item_get.wav", cube_engine::Sfx::ItemGet),
        ("sfx/boss_win.wav", cube_engine::Sfx::BossWin),
        ("sfx/death.wav", cube_engine::Sfx::Death),
        ("sfx/ui_move.wav", cube_engine::Sfx::UiMove),
        ("sfx/ui_confirm.wav", cube_engine::Sfx::UiConfirm),
        ("sfx/ui_cancel.wav", cube_engine::Sfx::UiCancel),
    ];
    let mut wavs_loaded = 0usize;
    for &(path, kind) in sfx_files {
        if let Ok(bytes) = std::fs::read(root.join(path)) {
            if game.audio.load_sfx_wav(kind, &bytes) {
                wavs_loaded += 1;
            }
        }
    }
    (rooms_loaded, sprites_loaded, wavs_loaded)
}

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5B3_1987);

    println!("THE CUBE — Act I: The Ashen Belfry [480×270] (seed {seed:016X})");
    println!("  Arrows/WASD/Stick    : Move (Hold Shift/L2 for Slick!)");
    println!("  Z / Space / Cross    : Jump / Momentum Long-Jump / Wall-Kick");
    println!("  Tap X / Left-Click   : Instant Ice Tackle (1 dmg)");
    println!("  Hold X / Left-Click  : 360 Bullet-Time Aimed Launch (2 dmg)");
    println!("  Hold C / Right-Click : Directional Triangular Frost Spikes (1 side)");
    println!("  UP                   : Read Stele / Speak / Rest at Cryo Font / Claim Relic");
    println!("  Enter: Pause Menu    | Tab / P: World Map | M: Music");

    let asset_root = resolve_asset_root();
    let save_path = asset_root.join(SAVE_FILE);
    let audio = AudioOutput::open();
    let mut game = CubeGame::new(audio.sample_rate, seed);
    if let Ok(saved) = std::fs::read_to_string(&save_path) {
        game.load_meta(&saved);
    }
    let (r_cnt, s_cnt, w_cnt) = reload_external_assets(&mut game, &asset_root);
    println!("Assets: {r_cnt} LDtk rooms, {s_cnt} PNG sprites, {w_cnt} WAV SFX (press F5 to hot-reload)");
    let mut pads = GamepadManager::new();

    let mut win = Window::new(
        "THE CUBE — Act I: The Ashen Belfry",
        SCREEN_W,
        SCREEN_H,
        WindowOptions {
            scale: Scale::X2,
            resize: true,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to open window");
    win.set_target_fps(0);
    win.set_cursor_visibility(false);

    let frame_dur = Duration::from_secs_f64(1.0 / 60.0);
    let mut next_frame = Instant::now();
    let mut muted = false;
    let mut prev_mouse: Option<(f32, f32)> = None;
    let mut prev_m_left = false;
    let mut prev_m_right = false;
    let mut mouse_aim_active = false;

    while win.is_open() && !game.should_quit {
        if win.is_key_pressed(Key::M, KeyRepeat::No) {
            game.audio.music_enabled = !game.audio.music_enabled;
        }
        if win.is_key_pressed(Key::F5, KeyRepeat::No) {
            let (r_cnt, s_cnt, w_cnt) = reload_external_assets(&mut game, &asset_root);
            println!("Hot-reloaded: {r_cnt} LDtk rooms, {s_cnt} PNG sprites, {w_cnt} WAV SFX");
            game.world.fx.banner = Some((
                "Assets Reloaded".into(),
                format!("{r_cnt} rooms   {s_cnt} sprites   {w_cnt} sfx"),
                0x7CF3FF,
                110,
            ));
        }
        if win.is_key_pressed(Key::F6, KeyRepeat::No) {
            game.audio.stereo_warm = !game.audio.stereo_warm;
        }
        #[cfg(debug_assertions)]
        {
            if win.is_key_pressed(Key::F7, KeyRepeat::No) {
                let shift = win.is_key_down(Key::LeftShift) || win.is_key_down(Key::RightShift);
                game.debug_cycle_room(if shift { -1 } else { 1 });
            }
            if win.is_key_pressed(Key::F8, KeyRepeat::No) {
                game.debug_toggle_spikes();
            }
            if win.is_key_pressed(Key::F10, KeyRepeat::No) {
                game.debug_toggle_overlay();
            }
        }
        if win.is_key_pressed(Key::F9, KeyRepeat::No) {
            muted = !muted;
        }
        let ctrl_shift = (win.is_key_down(Key::LeftCtrl) || win.is_key_down(Key::RightCtrl))
            && (win.is_key_down(Key::LeftShift) || win.is_key_down(Key::RightShift));
        if ctrl_shift && win.is_key_pressed(Key::R, KeyRepeat::No) {
            let ns = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(seed + 1);
            game.restart(ns, true);
        }

        let in_menu = game.world.mode != cube_engine::Mode::Playing;
        let (kb_mask, kb_slide, kb_spikes) = read_keyboard(&win);
        let pad = pads.poll();
        let (mut aim_x, mut aim_y) = (pad.aim_x, pad.aim_y);
        let mouse_slide = win.get_mouse_down(MouseButton::Left);
        let mouse_spikes = win.get_mouse_down(MouseButton::Right);
        let m_left_edge = mouse_slide && !prev_m_left;
        let m_right_edge = mouse_spikes && !prev_m_right;
        prev_m_left = mouse_slide;
        prev_m_right = mouse_spikes;
        let mpos = win.get_mouse_pos(MouseMode::Clamp);
        if let Some((_sx, sy)) = win.get_scroll_wheel() {
            if sy.abs() > 0.01 {
                game.mouse_scroll(if sy > 0.0 { -1 } else { 1 });
            }
        }
        if let Some((mx, my)) = mpos {
            let moved = prev_mouse
                .map(|(pmx, pmy)| (mx - pmx).abs() > 1.0 || (my - pmy).abs() > 1.0)
                .unwrap_or(false);
            if moved || mouse_slide || mouse_spikes {
                game.set_mouse_pos(mx, my, true);
                mouse_aim_active = true;
            }
            if in_menu {
                if moved {
                    game.mouse_menu_move(mx, my);
                }
                if m_left_edge {
                    game.mouse_menu_click(mx, my, false);
                } else if m_right_edge {
                    game.mouse_menu_click(mx, my, true);
                }
            }
            prev_mouse = Some((mx, my));
        }
        if (aim_x * aim_x + aim_y * aim_y) >= 0.05 {
            mouse_aim_active = false;
        } else if mouse_aim_active || mouse_slide || mouse_spikes {
            // Keep visible crosshair aim active even while strafing with WASD!
            if let Some((mx, my)) = mpos {
                let dx = mx - game.player_screen_x();
                let dy = my - game.player_screen_y();
                if dx * dx + dy * dy > 36.0 {
                    aim_x = dx;
                    aim_y = dy;
                }
            }
        }
        game.set_analog_aim(aim_x, aim_y);

        if pad.active {
            game.set_input_device(if pad.is_playstation {
                InputDevice::PlayStation
            } else {
                InputDevice::Xbox
            });
        } else if kb_mask != 0 || kb_slide || kb_spikes || mouse_slide || mouse_spikes {
            game.set_input_device(InputDevice::KeyboardMouse);
        }

        let input = InputState {
            buttons: kb_mask | pad.buttons,
        };
        let play_mouse_slide = !in_menu && mouse_slide;
        let play_mouse_spikes = !in_menu && mouse_spikes;
        let stereo = game.step_frame(
            input,
            kb_slide || play_mouse_slide || pad.slide_held,
            kb_spikes || play_mouse_spikes || pad.spikes_held,
        );
        if !muted {
            audio.push_stereo(&stereo);
        }

        if game.take_meta_dirty() {
            let _ = std::fs::write(&save_path, game.export_meta());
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
    game.flush_save();
    if game.meta.has_save {
        let _ = std::fs::write(&save_path, game.export_meta());
    }
}
