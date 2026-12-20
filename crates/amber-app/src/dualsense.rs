//! Native Windows HID reader for Sony PS5 DualSense (`054C:0CE6`) and DualSense Edge (`054C:0DF2`).
//! Works directly over USB and Bluetooth without Steam Input or DS4Windows.
//! Uses a non-blocking background thread so the 60 fps loop never stalls.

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
    use winapi::um::winnt::{
        FILE_SHARE_READ, FILE_SHARE_WRITE, GENERIC_READ, HANDLE,
    };

    use crate::gamepad::GamepadActions;
    use amber_engine::btn;

    // Standard Windows HID device interface GUID: {4D1E55B2-F16F-11CF-88CB-001111000030}
    const GUID_DEVINTERFACE_HID: GUID = GUID {
        Data1: 0x4D1E_55B2,
        Data2: 0xF16F,
        Data3: 0x11CF,
        Data4: [0x88, 0xCB, 0x00, 0x11, 0x11, 0x00, 0x00, 0x30],
    };

    const STICK_DEADZONE: i32 = 44; // ~0.34 of 128

    #[derive(Default, Clone, Copy)]
    struct RawButtons {
        nes_mask: u8,
        aim_x: f32,
        aim_y: f32,
        rapid_fire: bool,
        lb: bool,
        rb: bool,
        l2: bool,
        select_held: bool,
        connected: bool,
        report_id: u8,
        report_len: usize,
    }

    fn is_dualsense_path(path: &str) -> bool {
        let upper = path.to_ascii_uppercase();
        upper.contains("VID_054C")
            && (upper.contains("PID_0CE6") || upper.contains("PID_0DF2"))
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

                let mut req_size: DWORD = 0;
                SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut if_data,
                    ptr::null_mut(),
                    0,
                    &mut req_size,
                    ptr::null_mut(),
                );
                if req_size == 0 || req_size > 4096 {
                    continue;
                }

                let mut buf = vec![0u8; req_size as usize];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as DWORD;
                if SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut if_data,
                    detail,
                    req_size,
                    ptr::null_mut(),
                    ptr::null_mut(),
                ) == FALSE
                {
                    continue;
                }

                let path_ptr = (*detail).DevicePath.as_ptr();
                let mut len = 0usize;
                while *path_ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(path_ptr, len);
                let path_str = OsString::from_wide(slice).to_string_lossy().into_owned();
                if is_dualsense_path(&path_str) {
                    let mut wide = slice.to_vec();
                    wide.push(0);
                    found = Some(wide);
                    break;
                }
            }

            SetupDiDestroyDeviceInfoList(dev_info);
            found
        }
    }

    fn open_hid(path_w: &[u16]) -> Option<HANDLE> {
        unsafe {
            let h = CreateFileW(
                path_w.as_ptr(),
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
        // Select byte offsets by transport/report format:
        // - USB report 0x01 (>= 10 bytes, typically 64)
        // - BT extended report 0x31 (>= 11 bytes, typically 78)
        // - BT simple report 0x01 (exactly 10 bytes)
        let (lx, ly, l2_analog, b_face, b_shoulder) = match (buf[0], len) {
            (0x31, l) if l >= 11 => (buf[2], buf[3], buf[6], buf[9], buf[10]),
            (0x01, 10) => (buf[1], buf[2], 0u8, buf[5], buf[6]),
            (0x01, l) if l >= 10 => (buf[1], buf[2], buf[5], buf[8], buf[9]),
            _ => return None,
        };

        let mut nes = 0u8;
        // Left stick (center 0x80)
        let sx = lx as i32 - 128;
        let sy = ly as i32 - 128;
        if sx < -STICK_DEADZONE { nes |= btn::LEFT; }
        if sx > STICK_DEADZONE { nes |= btn::RIGHT; }
        if sy < -STICK_DEADZONE { nes |= btn::UP; }
        if sy > STICK_DEADZONE { nes |= btn::DOWN; }
        let aim_x = (sx as f32 / 127.0).clamp(-1.0, 1.0);
        let aim_y = (sy as f32 / 127.0).clamp(-1.0, 1.0);

        // D-pad hat (low nibble: 0=N, 1=NE, 2=E, 3=SE, 4=S, 5=SW, 6=W, 7=NW, 8=neutral)
        match b_face & 0x0F {
            0 => nes |= btn::UP,
            1 => nes |= btn::UP | btn::RIGHT,
            2 => nes |= btn::RIGHT,
            3 => nes |= btn::DOWN | btn::RIGHT,
            4 => nes |= btn::DOWN,
            5 => nes |= btn::DOWN | btn::LEFT,
            6 => nes |= btn::LEFT,
            7 => nes |= btn::UP | btn::LEFT,
            _ => {}
        }

        // Face buttons (Mega Man Legacy Collection layout)
        if (b_face & 0x10) != 0 { nes |= btn::B; }     // Square -> Shoot
        if (b_face & 0x20) != 0 { nes |= btn::A; }     // Cross  -> Jump
        if (b_face & 0x40) != 0 { nes |= btn::A; }     // Circle -> Jump
        let rapid_fire = (b_face & 0x80) != 0;         // Triangle -> Rapid-Fire Buster

        // Shoulders & system buttons
        let lb = (b_shoulder & 0x01) != 0;             // L1
        let rb = (b_shoulder & 0x02) != 0;             // R1
        let l2 = (b_shoulder & 0x04) != 0 || l2_analog > 80; // L2 (Rewind)
        let select_held = (b_shoulder & 0x10) != 0;    // Create / Share
        if select_held { nes |= btn::SELECT; }
        if (b_shoulder & 0x20) != 0 { nes |= btn::START; } // Options

        Some(RawButtons {
            nes_mask: nes,
            aim_x,
            aim_y,
            rapid_fire,
            lb,
            rb,
            l2,
            select_held,
            connected: true,
            report_id: buf[0],
            report_len: len,
        })
    }

    pub struct DualSenseReader {
        state: Arc<Mutex<RawButtons>>,
        prev_lb: bool,
        prev_rb: bool,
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
                        if let Some(parsed) = parse_dualsense_report(&report[..read_bytes as usize]) {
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
                prev_lb: false,
                prev_rb: false,
                announced: false,
            }
        }

        pub fn is_connected(&self) -> bool {
            self.state.lock().unwrap().connected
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

            let mut out = GamepadActions::default();
            if !st.connected {
                self.prev_lb = false;
                self.prev_rb = false;
                return out;
            }

            out.nes_mask = st.nes_mask;
            out.aim_x = st.aim_x;
            out.aim_y = st.aim_y;
            out.rapid_fire = st.rapid_fire;
            out.rewind = st.l2;

            let lb_edge = st.lb && !self.prev_lb;
            let rb_edge = st.rb && !self.prev_rb;
            self.prev_lb = st.lb;
            self.prev_rb = st.rb;

            if st.select_held {
                out.quick_load = lb_edge;
                out.quick_save = rb_edge;
            } else {
                out.weapon_prev = lb_edge;
                out.weapon_prev_held = st.lb;
                out.weapon_next = rb_edge;
                out.slide_held = st.rb;
            }

            out
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::gamepad::GamepadActions;
    pub struct DualSenseReader;
    impl DualSenseReader {
        pub fn new() -> Self { Self }
        pub fn is_connected(&self) -> bool { false }
        pub fn poll(&mut self) -> GamepadActions { GamepadActions::default() }
    }
}

pub use imp::DualSenseReader;
