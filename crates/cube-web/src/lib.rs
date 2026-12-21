//! Zero-dependency WebAssembly bridge for THE CUBE (`960×540` canvas, GitHub Pages / mobile).

use std::cell::RefCell;

use cube_engine::{CubeGame, InputDevice, InputState, Sfx, SCREEN_H, SCREEN_W};

struct WebState {
    game: CubeGame,
    rgba: Vec<u8>,
    audio_l: Vec<f32>,
    audio_r: Vec<f32>,
    meta_buf: Vec<u8>,
    sfx_buf: Vec<u8>,
}

thread_local! {
    static STATE: RefCell<Option<WebState>> = const { RefCell::new(None) };
}

fn fill_rgba(src: &[u32], dst: &mut [u8]) {
    for (i, &px) in src.iter().enumerate() {
        let o = i * 4;
        dst[o] = ((px >> 16) & 0xFF) as u8;
        dst[o + 1] = ((px >> 8) & 0xFF) as u8;
        dst[o + 2] = (px & 0xFF) as u8;
        dst[o + 3] = 255;
    }
}

fn fill_audio(stereo: &[i16], left: &mut Vec<f32>, right: &mut Vec<f32>) {
    let pairs = stereo.len() / 2;
    left.clear();
    right.clear();
    left.reserve(pairs);
    right.reserve(pairs);
    for i in 0..pairs {
        left.push(stereo[i * 2] as f32 / 32768.0);
        right.push(stereo[i * 2 + 1] as f32 / 32768.0);
    }
}

#[no_mangle]
pub extern "C" fn screen_w() -> u32 {
    SCREEN_W as u32
}

#[no_mangle]
pub extern "C" fn screen_h() -> u32 {
    SCREEN_H as u32
}

#[no_mangle]
pub extern "C" fn init(seed_lo: u32, seed_hi: u32, sample_rate: u32) {
    let seed = (seed_lo as u64) | ((seed_hi as u64) << 32);
    let mut game = CubeGame::new(sample_rate.max(8000), seed);
    game.render();
    let mut rgba = vec![0u8; SCREEN_W * SCREEN_H * 4];
    fill_rgba(&game.fb, &mut rgba);
    STATE.with(|s| {
        *s.borrow_mut() = Some(WebState {
            game,
            rgba,
            audio_l: Vec::with_capacity(1024),
            audio_r: Vec::with_capacity(1024),
            meta_buf: Vec::with_capacity(128),
            sfx_buf: Vec::new(),
        });
    });
}

#[no_mangle]
pub extern "C" fn restart(seed_lo: u32, seed_hi: u32) {
    let seed = (seed_lo as u64) | ((seed_hi as u64) << 32);
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.restart(seed, true);
            st.game.render();
            fill_rgba(&st.game.fb, &mut st.rgba);
        }
    });
}

#[no_mangle]
pub extern "C" fn player_screen_x() -> f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.player_screen_x())
            .unwrap_or(480.0)
    })
}

#[no_mangle]
pub extern "C" fn player_screen_y() -> f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.game.player_screen_y())
            .unwrap_or(270.0)
    })
}

#[no_mangle]
pub extern "C" fn set_aim(ax: f32, ay: f32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_analog_aim(ax, ay);
        }
    });
}

#[no_mangle]
pub extern "C" fn sfx_upload_prepare(len: u32) -> *mut u8 {
    const MAX_WAV_BYTES: usize = 2 * 1024 * 1024;
    if len == 0 || (len as usize) > MAX_WAV_BYTES {
        return std::ptr::null_mut();
    }
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let n = len as usize;
            st.sfx_buf.clear();
            st.sfx_buf.resize(n, 0);
            st.sfx_buf.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        }
    })
}

#[no_mangle]
pub extern "C" fn sfx_upload_commit(sfx_id: u8) -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if let Some(kind) = Sfx::from_id(sfx_id) {
                let bytes = std::mem::take(&mut st.sfx_buf);
                return if st.game.audio.load_sfx_wav(kind, &bytes) { 1 } else { 0 };
            }
        }
        0
    })
}

#[no_mangle]
pub extern "C" fn set_sample_rate(sample_rate: u32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.audio.set_sample_rate(sample_rate.max(8000));
        }
    });
}

#[no_mangle]
pub extern "C" fn set_input_device(id: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_input_device(InputDevice::from_id(id));
        }
    });
}

#[no_mangle]
pub extern "C" fn set_mouse_pos(sx: f32, sy: f32, visible: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.set_mouse_pos(sx, sy, visible != 0);
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_scroll(dy: i32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_scroll(if dy < 0 { -1 } else if dy > 0 { 1 } else { 0 });
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_menu_move(sx: f32, sy: f32) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_menu_move(sx, sy);
        }
    });
}

#[no_mangle]
pub extern "C" fn mouse_menu_click(sx: f32, sy: f32, right_click: u8) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.mouse_menu_click(sx, sy, right_click != 0);
        }
    });
}

#[no_mangle]
pub extern "C" fn is_in_menu() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| if st.game.world.mode != cube_engine::Mode::Playing { 1 } else { 0 })
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn step(
    buttons_mask: u16,
    slide_held: u8,
    spikes_held: u8,
    music_enabled: u8,
    stereo_warm: u8,
) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.audio.music_enabled = music_enabled != 0;
            st.game.audio.stereo_warm = stereo_warm != 0;

            let stereo = st.game.step_frame(
                InputState {
                    buttons: buttons_mask,
                },
                slide_held != 0,
                spikes_held != 0,
            );

            fill_audio(&stereo, &mut st.audio_l, &mut st.audio_r);
            st.game.render();
            fill_rgba(&st.game.fb, &mut st.rgba);
        }
    });
}

#[no_mangle]
pub extern "C" fn should_quit() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if st.game.should_quit {
                st.game.should_quit = false;
                1
            } else {
                0
            }
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_dirty() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if st.game.take_meta_dirty() {
                1
            } else {
                0
            }
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_export_prepare() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let enc = st.game.export_meta();
            st.meta_buf.clear();
            st.meta_buf.extend_from_slice(enc.as_bytes());
            st.meta_buf.len() as u32
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn flush_save() -> u32 {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.flush_save();
            if st.game.take_meta_dirty() { 1 } else { 0 }
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_buf_ptr() -> *const u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.meta_buf.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn meta_import_prepare(len: u32) -> *mut u8 {
    const MAX_META_BYTES: usize = 256;
    if len == 0 || (len as usize) > MAX_META_BYTES {
        return std::ptr::null_mut();
    }
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            let n = len as usize;
            st.meta_buf.clear();
            st.meta_buf.resize(n, 0);
            st.meta_buf.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        }
    })
}

#[no_mangle]
pub extern "C" fn meta_import_commit() {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            if let Ok(text) = std::str::from_utf8(&st.meta_buf) {
                let s_owned = text.to_owned();
                st.game.load_meta(&s_owned);
                st.game.render();
                fill_rgba(&st.game.fb, &mut st.rgba);
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn fb_ptr() -> *const u8 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.rgba.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn fb_len() -> u32 {
    (SCREEN_W * SCREEN_H * 4) as u32
}

#[no_mangle]
pub extern "C" fn audio_l_ptr() -> *const f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_l.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn audio_r_ptr() -> *const f32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_r.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[no_mangle]
pub extern "C" fn audio_len() -> u32 {
    STATE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|st| st.audio_l.len() as u32)
            .unwrap_or(0)
    })
}
