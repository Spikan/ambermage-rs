//! Native Windows HID reader for Sony PS5 DualSense (`054C:0CE6`) and DualSense Edge (`054C:0DF2`).
//! Works directly over USB and Bluetooth without Steam Input or DS4Windows.

#[cfg(windows)]
mod imp {
    use std::ffi::OsString;
    use std::mem;
    use std::os::windows::ffi::OsStringExt;
    use std::ptr;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use winapi::shared::guiddef::GUID;
    use winapi::shared::minwindef::{DWORD, FALSE};
    use winapi::um::fileapi::{CreateFileW, ReadFile, OPEN_EXISTING};
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::setupapi::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
    };
    use winapi::um::winnt::{FILE_SHARE_READ, FILE_SHARE_WRITE, GENERIC_READ, HANDLE};

    use crate::gamepad::GamepadActions;
    use cube_engine::btn;

    const GUID_DEVINTERFACE_HID: GUID = GUID {
        Data1: 0x4D1E_55B2,
        Data2: 0xF16F,
        Data3: 0x11CF,
        Data4: [0x88, 0xCB, 0x00, 0x11, 0x11, 0x00, 0x00, 0x30],
    };

    const STICK_DEADZONE: i32 = 44;

    #[derive(Default, Clone, Copy)]
    struct RawButtons {
        buttons: u16,
        aim_x: f32,
        aim_y: f32,
        slide_held: bool,
        spikes_held: bool,
        connected: bool,
        report_id: u8,
        report_len: usize,
    }

    fn is_dualsense_path(path: &str) -> bool {
        let upper = path.to_ascii_uppercase();
        upper.contains("VID_054C") && (upper.contains("PID_0CE6") || upper.contains("PID_0DF2"))
    }

    fn find_dualsense_path() -> Option<Vec<u16>> {
        unsafe {
            let dev_info = SetupDiGetClassDevsW(
                &GUID_DEVINTERFACE_HID,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if dev_info == INVALID_HANDLE_VALUE {
                return None;
            }

            let mut index: DWORD = 0;
            let mut found = None;
            loop {
                let mut if_data: SP_DEVICE_INTERFACE_DATA = mem::zeroed();
                if_data.cbSize = mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as DWORD;
                if SetupDiEnumDeviceInterfaces(
                    dev_info,
                    ptr::null_mut(),
                    &GUID_DEVINTERFACE_HID,
                    index,
                    &mut if_data,
                ) == FALSE
                {
                    break;
                }
                index += 1;

                let mut required: DWORD = 0;
                SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut if_data,
                    ptr::null_mut(),
                    0,
                    &mut required,
                    ptr::null_mut(),
                );
                if required == 0 || required > 4096 {
                    continue;
                }

                let mut buf = vec![0u32; (required as usize + 3) / 4];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = if mem::size_of::<usize>() == 8 { 8 } else { 6 };

                if SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut if_data,
                    detail,
                    required,
                    ptr::null_mut(),
                    ptr::null_mut(),
                ) == FALSE
                {
                    continue;
                }

                let path_ptr = (*detail).DevicePath.as_ptr();
                let max_wchars = (required as usize).saturating_sub(4) / 2;
                let mut wlen = 0usize;
                while wlen < max_wchars && *path_ptr.add(wlen) != 0 {
                    wlen += 1;
                }
                let slice = std::slice::from_raw_parts(path_ptr, wlen);
                let os = OsString::from_wide(slice);
                if let Some(s) = os.to_str() {
                    if is_dualsense_path(s) {
                        let lower = s.to_ascii_lowercase();
                        let is_primary = !lower.contains("&col") || lower.contains("&col01#");
                        let mut wide = slice.to_vec();
                        wide.push(0);
                        found = Some(wide);
                        if is_primary {
                            break;
                        }
                    }
                }
            }

            SetupDiDestroyDeviceInfoList(dev_info);
            found
        }
    }

    fn open_hid(path_wide: &[u16]) -> Option<HANDLE> {
        unsafe {
            let h = CreateFileW(
                path_wide.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null_mut(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                None
            } else {
                Some(h)
            }
        }
    }

    fn parse_dualsense_report(buf: &[u8]) -> Option<RawButtons> {
        let len = buf.len();
        if len == 0 {
            return None;
        }
        let (lx, ly, l2_analog, r2_analog, b_face, b_shoulder) = match (buf[0], len) {
            (0x31, l) if l >= 11 => (buf[2], buf[3], buf[6], buf[7], buf[9], buf[10]),
            (0x01, 10) => (buf[1], buf[2], 0u8, 0u8, buf[5], buf[6]),
            (0x01, l) if l >= 10 => (buf[1], buf[2], buf[5], buf[6], buf[8], buf[9]),
            _ => return None,
        };

        let mut buttons = 0u16;
        let sx = lx as i32 - 128;
        let sy = ly as i32 - 128;
        if sx < -STICK_DEADZONE {
            buttons |= btn::LEFT;
        }
        if sx > STICK_DEADZONE {
            buttons |= btn::RIGHT;
        }
        if sy < -STICK_DEADZONE {
            buttons |= btn::UP;
        }
        if sy > STICK_DEADZONE {
            buttons |= btn::DOWN;
        }
        let aim_x = (sx as f32 / 127.0).clamp(-1.0, 1.0);
        let aim_y = (sy as f32 / 127.0).clamp(-1.0, 1.0);

        match b_face & 0x0F {
            0 => buttons |= btn::UP,
            1 => buttons |= btn::UP | btn::RIGHT,
            2 => buttons |= btn::RIGHT,
            3 => buttons |= btn::DOWN | btn::RIGHT,
            4 => buttons |= btn::DOWN,
            5 => buttons |= btn::DOWN | btn::LEFT,
            6 => buttons |= btn::LEFT,
            7 => buttons |= btn::UP | btn::LEFT,
            _ => {}
        }

        let square = (b_face & 0x10) != 0;
        let circle = (b_face & 0x40) != 0;
        let lb = (b_shoulder & 0x01) != 0;
        let rb = (b_shoulder & 0x02) != 0;
        let l2 = (b_shoulder & 0x04) != 0 || l2_analog > 80;
        let r2 = (b_shoulder & 0x08) != 0 || r2_analog > 80;
        if square {
            buttons |= btn::SLICK;
        }
        if circle {
            buttons |= btn::CANCEL | btn::SLIDE;
        } else if r2 {
            buttons |= btn::SLIDE;
        }
        if (b_face & 0x20) != 0 {
            buttons |= btn::JUMP;
        }
        let triangle = (b_face & 0x80) != 0;
        if (b_shoulder & 0x10) != 0 {
            buttons |= btn::MAP;
        }
        if (b_shoulder & 0x20) != 0 {
            buttons |= btn::PAUSE;
        }

        Some(RawButtons {
            buttons,
            aim_x,
            aim_y,
            slide_held: circle || rb || r2,
            spikes_held: triangle || lb || l2,
            connected: true,
            report_id: buf[0],
            report_len: len,
        })
    }

    pub struct DualSenseReader {
        state: Arc<Mutex<RawButtons>>,
        announced: bool,
    }

    impl DualSenseReader {
        pub fn new() -> Self {
            let state = Arc::new(Mutex::new(RawButtons::default()));
            let state_bg = Arc::clone(&state);

            thread::spawn(move || {
                let mut report = [0u8; 128];
                loop {
                    let Some(path_w) = find_dualsense_path() else {
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    };
                    let Some(handle) = open_hid(&path_w) else {
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    };

                    {
                        let mut st = state_bg.lock().unwrap();
                        st.connected = true;
                    }

                    loop {
                        let mut read_bytes: DWORD = 0;
                        let ok = unsafe {
                            ReadFile(
                                handle,
                                report.as_mut_ptr() as *mut _,
                                report.len() as DWORD,
                                &mut read_bytes,
                                ptr::null_mut(),
                            )
                        };
                        if ok == FALSE || read_bytes == 0 {
                            break;
                        }
                        if let Some(parsed) = parse_dualsense_report(&report[..read_bytes as usize])
                        {
                            let mut st = state_bg.lock().unwrap();
                            *st = parsed;
                        }
                    }

                    unsafe {
                        CloseHandle(handle);
                    }
                    {
                        let mut st = state_bg.lock().unwrap();
                        *st = RawButtons::default();
                    }
                    thread::sleep(Duration::from_secs(1));
                }
            });

            Self {
                state,
                announced: false,
            }
        }

        pub fn poll(&mut self) -> GamepadActions {
            let st = *self.state.lock().unwrap();
            if st.connected && !self.announced {
                println!(
                    "PS5 DualSense connected (native HID, report 0x{:02X}, {} bytes)!",
                    st.report_id, st.report_len
                );
                self.announced = true;
            } else if !st.connected && self.announced {
                println!("PS5 DualSense disconnected.");
                self.announced = false;
            }

            if !st.connected {
                return GamepadActions::default();
            }

            let active = st.buttons != 0
                || st.slide_held
                || st.spikes_held
                || (st.aim_x * st.aim_x + st.aim_y * st.aim_y) > 0.048;
            GamepadActions {
                buttons: st.buttons,
                slide_held: st.slide_held,
                spikes_held: st.spikes_held,
                aim_x: st.aim_x,
                aim_y: st.aim_y,
                active,
                is_playstation: true,
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::gamepad::GamepadActions;
    pub struct DualSenseReader;
    impl DualSenseReader {
        pub fn new() -> Self {
            Self
        }
        pub fn poll(&mut self) -> GamepadActions {
            GamepadActions::default()
        }
    }
}

pub use imp::DualSenseReader;
