//! Zero-dependency WebAssembly bridge for Amber Mage (GitHub Pages / mobile browsers).
//! Exposes a tiny C ABI directly over WASM linear memory — no wasm-bindgen or bundler needed!

use std::cell::RefCell;

use amber_engine::{AmberGame, InputState, SCREEN_H, SCREEN_W};

struct WebState {
    game: AmberGame,
    rgba: Vec<u8>,
    audio_l: Vec<f32>,
    audio_r: Vec<f32>,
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
    let mut game = AmberGame::new(sample_rate.max(8000), seed);
    game.render();
    let mut rgba = vec![0u8; SCREEN_W * SCREEN_H * 4];
    fill_rgba(&game.fb, &mut rgba);
    STATE.with(|s| {
        *s.borrow_mut() = Some(WebState {
            game,
            rgba,
            audio_l: Vec::with_capacity(1024),
            audio_r: Vec::with_capacity(1024),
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
pub extern "C" fn step(
    p1_mask: u8,
    dash: u8,
    rewind: u8,
    music_enabled: u8,
    show_debug: u8,
    stereo_warm: u8,
) {
    STATE.with(|s| {
        if let Some(ref mut st) = *s.borrow_mut() {
            st.game.audio.music_enabled = music_enabled != 0;
            st.game.audio.stereo_warm = stereo_warm != 0;
            st.game.show_debug = show_debug != 0;

            let stereo = if rewind != 0 {
                st.game.rewind_frame();
                st.game.audio.step_frame_stereo(false, false)
            } else {
                st.game.step_frame(InputState { p1: p1_mask, p2: 0 }, dash != 0)
            };

            fill_audio(&stereo, &mut st.audio_l, &mut st.audio_r);
            st.game.render();
            fill_rgba(&st.game.fb, &mut st.rgba);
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
