//! Cross-platform virtual-key/flag constants and ABI-verified raw Win32 FFI bindings.
//!
//! Zero external crates are required so the workspace builds cleanly both offline
//! and on GitHub Actions `windows-latest` (`x86_64-pc-windows-msvc`).

#![allow(dead_code, non_camel_case_types, clippy::upper_case_acronyms)]

// -----------------------------------------------------------------------------
// Virtual-Key (VK) & Win32 Input Constants (shared across OSes for unit testing)
// -----------------------------------------------------------------------------

pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12; // Alt
pub const VK_CAPITAL: u32 = 0x14; // Caps Lock
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRIOR: u32 = 0x21; // Page Up
pub const VK_NEXT: u32 = 0x22; // Page Down
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_INSERT: u32 = 0x2D;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_RCONTROL: u32 = 0xA3;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_RMENU: u32 = 0xA5;

pub const VK_OEM_1: u32 = 0xBA; // ;:
pub const VK_OEM_PLUS: u32 = 0xBB; // =+
pub const VK_OEM_COMMA: u32 = 0xBC; // ,<
pub const VK_OEM_MINUS: u32 = 0xBD; // -_
pub const VK_OEM_PERIOD: u32 = 0xBE; // .>
pub const VK_OEM_2: u32 = 0xBF; // /?
pub const VK_OEM_3: u32 = 0xC0; // `~
pub const VK_OEM_4: u32 = 0xDB; // [{
pub const VK_OEM_5: u32 = 0xDC; // \|
pub const VK_OEM_6: u32 = 0xDD; // ]}
pub const VK_OEM_7: u32 = 0xDE; // '"

pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_UNICODE: u32 = 0x0004;
pub const LLKHF_INJECTED: u32 = 0x0010;
pub const INPUT_KEYBOARD: u32 = 1;
pub const WH_KEYBOARD_LL: i32 = 13;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;

pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;
pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;

pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const MF_UNCHECKED: u32 = 0x0000_0000;
pub const MF_GRAYED: u32 = 0x0000_0001;

pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;

pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;
pub const HWND_MESSAGE: isize = -3;

// Window & Control Messages / Styles (Settings UI)
pub const WM_CREATE: u32 = 0x0001;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;

pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_GROUP: u32 = 0x0002_0000;
pub const WS_BORDER: u32 = 0x0080_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;

pub const BS_PUSHBUTTON: u32 = 0x0000;
pub const BS_DEFPUSHBUTTON: u32 = 0x0001;
pub const BS_AUTOCHECKBOX: u32 = 0x0003;
pub const BS_GROUPBOX: u32 = 0x0007;
pub const BS_AUTORADIOBUTTON: u32 = 0x0009;

pub const ES_AUTOHSCROLL: u32 = 0x0080;

pub const LBS_NOTIFY: u32 = 0x0001;
pub const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;

pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_UNCHECKED: usize = 0;
pub const BST_CHECKED: usize = 1;

pub const LB_ADDSTRING: u32 = 0x0180;
pub const LB_DELETESTRING: u32 = 0x0182;
pub const LB_RESETCONTENT: u32 = 0x0184;
pub const LB_GETCURSEL: u32 = 0x0188;
pub const LB_GETCOUNT: u32 = 0x018B;
pub const LB_ERR: isize = -1;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const COLOR_BTNFACE: isize = 15;
pub const IDC_ARROW: usize = 32512;
pub const DEFAULT_GUI_FONT: i32 = 17;

pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const DEFAULT_CHARSET: u32 = 1;
pub const OUT_DEFAULT_PRECIS: u32 = 0;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const DEFAULT_PITCH: u32 = 0;
pub const FF_SWISS: u32 = 2 << 4;

// Registry (Autostart)
pub const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const ERROR_SUCCESS: i32 = 0;
pub const ERROR_FILE_NOT_FOUND: i32 = 2;

// Phase 3.5: Hotkeys, Clipboard, Process Snapshot, Balloon Tips, Float Badge
pub const VK_F9: u32 = 0x78;
pub const VK_C: u32 = 0x43;
pub const VK_V: u32 = 0x56;
pub const LLKHF_UP: u32 = 0x0080;

pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;

pub const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
pub const INVALID_HANDLE_VALUE: isize = -1;

pub const NIF_INFO: u32 = 0x0000_0010;
pub const NIIF_INFO: u32 = 0x0000_0001;
pub const NIIF_WARNING: u32 = 0x0000_0002;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub const LWA_ALPHA: u32 = 0x0000_0002;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const HWND_TOPMOST: isize = -1;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;

pub const WM_PAINT: u32 = 0x000F;
pub const WM_TIMER: u32 = 0x0113;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const TRANSPARENT_BK: i32 = 1;
pub const PS_SOLID: i32 = 0;
pub const MF_POPUP: u32 = 0x0000_0010;

// Modern Dark UI: owner-draw, ComboBox, DWM dark title bar, redraw, cursors, icons
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORLISTBOX: u32 = 0x0134;
pub const WM_CTLCOLORBTN: u32 = 0x0135;
pub const WM_CTLCOLORDLG: u32 = 0x0136;

pub const ICON_SMALL: usize = 0;
pub const ICON_BIG: usize = 1;
pub const IDI_APP_ICON: usize = 1;
pub const IDC_HAND: usize = 32649;

pub const BS_OWNERDRAW: u32 = 0x0000_000B;
pub const SS_NOTIFY: u32 = 0x0000_0100;

pub const CBN_SELCHANGE: usize = 1;
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const CBS_HASSTRINGS: u32 = 0x0200;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_RESETCONTENT: u32 = 0x014B;
pub const CB_SETCURSEL: u32 = 0x014E;

pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_DISABLED: u32 = 0x0004;
pub const ODS_FOCUS: u32 = 0x0010;

pub const DT_LEFT: u32 = 0x0000;
pub const DT_END_ELLIPSIS: u32 = 0x8000;
pub const NULL_PEN: i32 = 8;
pub const FW_BOLD: i32 = 700;

pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const RDW_INVALIDATE: u32 = 0x0001;
pub const RDW_ERASE: u32 = 0x0004;
pub const RDW_ALLCHILDREN: u32 = 0x0080;
pub const RDW_UPDATENOW: u32 = 0x0100;

// -----------------------------------------------------------------------------
// UTF-16 Helpers (shared across OSes)
// -----------------------------------------------------------------------------

/// Encodes `s` into a NUL-terminated UTF-16 vector.
pub fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

/// Copies `s` as NUL-terminated UTF-16 into a fixed-size buffer, truncating safely if needed.
pub fn write_wide_fixed<const N: usize>(dst: &mut [u16; N], s: &str) {
    dst.fill(0);
    if N == 0 {
        return;
    }
    let max_units = N - 1;
    let mut written = 0usize;
    let mut buf = [0u16; 2];
    for ch in s.chars() {
        let encoded = ch.encode_utf16(&mut buf);
        if written + encoded.len() > max_units {
            break;
        }
        for &unit in encoded.iter() {
            dst[written] = unit;
            written += 1;
        }
    }
    dst[written] = 0;
}

// -----------------------------------------------------------------------------
// Raw Win32 ABI Types & Functions (Windows only)
// -----------------------------------------------------------------------------

#[cfg(windows)]
pub mod os {
    use core::ffi::c_void;

    pub type HWND = isize;
    pub type HINSTANCE = isize;
    pub type HMODULE = isize;
    pub type HHOOK = isize;
    pub type HICON = isize;
    pub type HCURSOR = isize;
    pub type HBRUSH = isize;
    pub type HMENU = isize;
    pub type HBITMAP = isize;
    pub type HDC = isize;
    pub type HFONT = isize;
    pub type HKEY = isize;
    pub type HANDLE = isize;
    pub type BOOL = i32;
    pub type UINT = u32;
    pub type DWORD = u32;
    pub type WPARAM = usize;
    pub type LPARAM = isize;
    pub type LRESULT = isize;

    pub type HOOKPROC = Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>;
    pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct POINT {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct RECT {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct MSG {
        pub hwnd: HWND,
        pub message: UINT,
        pub w_param: WPARAM,
        pub l_param: LPARAM,
        pub time: DWORD,
        pub pt: POINT,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct KBDLLHOOKSTRUCT {
        pub vk_code: DWORD,
        pub scan_code: DWORD,
        pub flags: DWORD,
        pub time: DWORD,
        pub dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct MOUSEINPUT {
        pub dx: i32,
        pub dy: i32,
        pub mouse_data: DWORD,
        pub dw_flags: DWORD,
        pub time: DWORD,
        pub dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct KEYBDINPUT {
        pub w_vk: u16,
        pub w_scan: u16,
        pub dw_flags: DWORD,
        pub time: DWORD,
        pub dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct HARDWAREINPUT {
        pub u_msg: DWORD,
        pub w_param_l: u16,
        pub w_param_h: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub union INPUT_UNION {
        pub mi: MOUSEINPUT,
        pub ki: KEYBDINPUT,
        pub hi: HARDWAREINPUT,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct INPUT {
        pub input_type: DWORD,
        pub u: INPUT_UNION,
    }

    impl INPUT {
        pub fn keyboard_vk(vk: u16, key_up: bool, extra_info: usize) -> Self {
            Self {
                input_type: super::INPUT_KEYBOARD,
                u: INPUT_UNION {
                    ki: KEYBDINPUT {
                        w_vk: vk,
                        w_scan: 0,
                        dw_flags: if key_up { super::KEYEVENTF_KEYUP } else { 0 },
                        time: 0,
                        dw_extra_info: extra_info,
                    },
                },
            }
        }

        pub fn keyboard_unicode(utf16: u16, key_up: bool, extra_info: usize) -> Self {
            let mut flags = super::KEYEVENTF_UNICODE;
            if key_up {
                flags |= super::KEYEVENTF_KEYUP;
            }
            Self {
                input_type: super::INPUT_KEYBOARD,
                u: INPUT_UNION {
                    ki: KEYBDINPUT {
                        w_vk: 0,
                        w_scan: utf16,
                        dw_flags: flags,
                        time: 0,
                        dw_extra_info: extra_info,
                    },
                },
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct WNDCLASSEXW {
        pub cb_size: UINT,
        pub style: UINT,
        pub lpfn_wnd_proc: WNDPROC,
        pub cb_cls_extra: i32,
        pub cb_wnd_extra: i32,
        pub h_instance: HINSTANCE,
        pub h_icon: HICON,
        pub h_cursor: HCURSOR,
        pub hbr_background: HBRUSH,
        pub lpsz_menu_name: *const u16,
        pub lpsz_class_name: *const u16,
        pub h_icon_sm: HICON,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct GUID {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NOTIFYICONDATAW {
        pub cb_size: DWORD,
        pub h_wnd: HWND,
        pub u_id: UINT,
        pub u_flags: UINT,
        pub u_callback_message: UINT,
        pub h_icon: HICON,
        pub sz_tip: [u16; 128],
        pub dw_state: DWORD,
        pub dw_state_mask: DWORD,
        pub sz_info: [u16; 256],
        pub u_timeout_or_version: UINT,
        pub sz_info_title: [u16; 64],
        pub dw_info_flags: DWORD,
        pub guid_item: GUID,
        pub h_balloon_icon: HICON,
    }

    impl Default for NOTIFYICONDATAW {
        fn default() -> Self {
            Self {
                cb_size: core::mem::size_of::<Self>() as DWORD,
                h_wnd: 0,
                u_id: 0,
                u_flags: 0,
                u_callback_message: 0,
                h_icon: 0,
                sz_tip: [0u16; 128],
                dw_state: 0,
                dw_state_mask: 0,
                sz_info: [0u16; 256],
                u_timeout_or_version: 0,
                sz_info_title: [0u16; 64],
                dw_info_flags: 0,
                guid_item: GUID::default(),
                h_balloon_icon: 0,
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct BITMAPINFOHEADER {
        pub bi_size: DWORD,
        pub bi_width: i32,
        pub bi_height: i32,
        pub bi_planes: u16,
        pub bi_bit_count: u16,
        pub bi_compression: DWORD,
        pub bi_size_image: DWORD,
        pub bi_x_pels_per_meter: i32,
        pub bi_y_pels_per_meter: i32,
        pub bi_clr_used: DWORD,
        pub bi_clr_important: DWORD,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct RGBQUAD {
        pub rgb_blue: u8,
        pub rgb_green: u8,
        pub rgb_red: u8,
        pub rgb_reserved: u8,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct BITMAPINFO {
        pub bmi_header: BITMAPINFOHEADER,
        pub bmi_colors: [RGBQUAD; 1],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct ICONINFO {
        pub f_icon: BOOL,
        pub x_hotspot: DWORD,
        pub y_hotspot: DWORD,
        pub hbm_mask: HBITMAP,
        pub hbm_color: HBITMAP,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PROCESSENTRY32W {
        pub dw_size: DWORD,
        pub cnt_usage: DWORD,
        pub th32_process_id: DWORD,
        pub th32_default_heap_id: usize,
        pub th32_module_id: DWORD,
        pub cnt_threads: DWORD,
        pub th32_parent_process_id: DWORD,
        pub pc_pri_class_base: i32,
        pub dw_flags: DWORD,
        pub sz_exe_file: [u16; 260],
    }

    impl Default for PROCESSENTRY32W {
        fn default() -> Self {
            Self {
                dw_size: core::mem::size_of::<Self>() as DWORD,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                cnt_threads: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0u16; 260],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct PAINTSTRUCT {
        pub hdc: HDC,
        pub f_erase: BOOL,
        pub rc_paint: RECT,
        pub f_restore: BOOL,
        pub f_inc_update: BOOL,
        pub rgb_reserved: [u8; 32],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct DRAWITEMSTRUCT {
        pub ctl_type: UINT,
        pub ctl_id: UINT,
        pub item_id: UINT,
        pub item_action: UINT,
        pub item_state: UINT,
        pub hwnd_item: HWND,
        pub hdc: HDC,
        pub rc_item: RECT,
        pub item_data: usize,
    }

    // Compile-time ABI layout verification for Windows x64.
    #[cfg(target_pointer_width = "64")]
    const _: () = {
        assert!(core::mem::size_of::<KBDLLHOOKSTRUCT>() == 24);
        assert!(core::mem::size_of::<MOUSEINPUT>() == 32);
        assert!(core::mem::size_of::<KEYBDINPUT>() == 24);
        assert!(core::mem::size_of::<HARDWAREINPUT>() == 8);
        assert!(core::mem::size_of::<INPUT>() == 40);
        assert!(core::mem::size_of::<MSG>() == 48);
        assert!(core::mem::size_of::<WNDCLASSEXW>() == 80);
        assert!(core::mem::size_of::<NOTIFYICONDATAW>() == 976);
        assert!(core::mem::size_of::<BITMAPINFOHEADER>() == 40);
        assert!(core::mem::size_of::<ICONINFO>() == 32);
        assert!(core::mem::size_of::<PROCESSENTRY32W>() == 568);
        assert!(core::mem::size_of::<PAINTSTRUCT>() == 72);
        assert!(core::mem::size_of::<DRAWITEMSTRUCT>() == 64);
    };

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn SetWindowsHookExW(
            id_hook: i32,
            lpfn: HOOKPROC,
            hmod: HINSTANCE,
            dw_thread_id: DWORD,
        ) -> HHOOK;
        pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
        pub fn CallNextHookEx(hhk: HHOOK, n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        pub fn SendInput(c_inputs: UINT, p_inputs: *const INPUT, cb_size: i32) -> UINT;
        pub fn GetAsyncKeyState(v_key: i32) -> i16;
        pub fn GetKeyState(n_virt_key: i32) -> i16;
        pub fn GetForegroundWindow() -> HWND;
        pub fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut DWORD) -> DWORD;
        pub fn GetClassNameW(h_wnd: HWND, lp_class_name: *mut u16, n_max_count: i32) -> i32;
        pub fn GetWindowRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;

        pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
        pub fn CreateWindowExW(
            dw_ex_style: DWORD,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: DWORD,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: HWND,
            h_menu: HMENU,
            h_instance: HINSTANCE,
            lp_param: *mut c_void,
        ) -> HWND;
        pub fn DestroyWindow(h_wnd: HWND) -> BOOL;
        pub fn DefWindowProcW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        pub fn GetMessageW(
            lp_msg: *mut MSG,
            h_wnd: HWND,
            w_msg_filter_min: UINT,
            w_msg_filter_max: UINT,
        ) -> BOOL;
        pub fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
        pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
        pub fn PostQuitMessage(n_exit_code: i32);
        pub fn PostMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;

        pub fn CreatePopupMenu() -> HMENU;
        pub fn AppendMenuW(
            h_menu: HMENU,
            u_flags: UINT,
            u_id_new_item: usize,
            lp_new_item: *const u16,
        ) -> BOOL;
        pub fn TrackPopupMenu(
            h_menu: HMENU,
            u_flags: UINT,
            x: i32,
            y: i32,
            n_reserved: i32,
            h_wnd: HWND,
            prc_rect: *const RECT,
        ) -> BOOL;
        pub fn DestroyMenu(h_menu: HMENU) -> BOOL;
        pub fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
        pub fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
        pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
        pub fn DestroyIcon(h_icon: HICON) -> BOOL;
        pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
        pub fn IsWindow(h_wnd: HWND) -> BOOL;
        pub fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> BOOL;
        pub fn SendMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        pub fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
        pub fn GetWindowTextLengthW(h_wnd: HWND) -> i32;
        pub fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> BOOL;
        pub fn GetSystemMetrics(n_index: i32) -> i32;
        pub fn GetDpiForWindow(h_wnd: HWND) -> UINT;
        pub fn EnableWindow(h_wnd: HWND, b_enable: BOOL) -> BOOL;

        // Clipboard
        pub fn OpenClipboard(h_wnd_new_owner: HWND) -> BOOL;
        pub fn CloseClipboard() -> BOOL;
        pub fn EmptyClipboard() -> BOOL;
        pub fn GetClipboardData(u_format: UINT) -> HANDLE;
        pub fn SetClipboardData(u_format: UINT, h_mem: HANDLE) -> HANDLE;

        // Overlay / Painting / Timers
        pub fn SetLayeredWindowAttributes(
            hwnd: HWND,
            cr_key: DWORD,
            b_alpha: u8,
            dw_flags: DWORD,
        ) -> BOOL;
        pub fn SetWindowPos(
            h_wnd: HWND,
            h_wnd_insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: UINT,
        ) -> BOOL;
        pub fn InvalidateRect(h_wnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
        pub fn BeginPaint(h_wnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
        pub fn EndPaint(h_wnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
        pub fn DrawTextW(
            hdc: HDC,
            lpch_text: *const u16,
            cch_text: i32,
            lprc: *mut RECT,
            format: UINT,
        ) -> i32;
        pub fn SetTimer(
            h_wnd: HWND,
            n_id_event: usize,
            u_elapse: UINT,
            lp_timer_func: *const c_void,
        ) -> usize;
        pub fn KillTimer(h_wnd: HWND, u_id_event: usize) -> BOOL;
        pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
        pub fn GetClientRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
        pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
        pub fn RedrawWindow(
            h_wnd: HWND,
            lprc_update: *const RECT,
            hrgn_update: isize,
            flags: UINT,
        ) -> BOOL;
        pub fn AdjustWindowRectExForDpi(
            lp_rect: *mut RECT,
            dw_style: DWORD,
            b_menu: BOOL,
            dw_ex_style: DWORD,
            dpi: UINT,
        ) -> BOOL;
        pub fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
        pub fn GetModuleFileNameW(
            h_module: HMODULE,
            lp_filename: *mut u16,
            n_size: DWORD,
        ) -> DWORD;
        pub fn OpenProcess(
            dw_desired_access: DWORD,
            b_inherit_handle: BOOL,
            dw_process_id: DWORD,
        ) -> HANDLE;
        pub fn CloseHandle(h_object: HANDLE) -> BOOL;
        pub fn QueryFullProcessImageNameW(
            h_process: HANDLE,
            dw_flags: DWORD,
            lp_exe_name: *mut u16,
            lpdw_size: *mut DWORD,
        ) -> BOOL;
        pub fn CreateMutexW(
            lp_mutex_attributes: *mut c_void,
            b_initial_owner: BOOL,
            lp_name: *const u16,
        ) -> HANDLE;
        pub fn GetLastError() -> DWORD;
        pub fn Sleep(dw_milliseconds: DWORD);
        pub fn GlobalAlloc(u_flags: UINT, dw_bytes: usize) -> HANDLE;
        pub fn GlobalLock(h_mem: HANDLE) -> *mut c_void;
        pub fn GlobalUnlock(h_mem: HANDLE) -> BOOL;
        pub fn GlobalFree(h_mem: HANDLE) -> HANDLE;
        pub fn CreateToolhelp32Snapshot(dw_flags: DWORD, th32_process_id: DWORD) -> HANDLE;
        pub fn Process32FirstW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
        pub fn Process32NextW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        pub fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NOTIFYICONDATAW) -> BOOL;
        pub fn ShellExecuteW(
            hwnd: HWND,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        pub fn CreateDIBSection(
            hdc: HDC,
            pbmi: *const BITMAPINFO,
            usage: UINT,
            ppv_bits: *mut *mut c_void,
            h_section: HANDLE,
            offset: DWORD,
        ) -> HBITMAP;
        pub fn CreateBitmap(
            n_width: i32,
            n_height: i32,
            n_planes: UINT,
            n_bit_count: UINT,
            lp_bits: *const c_void,
        ) -> HBITMAP;
        pub fn CreateFontW(
            c_height: i32,
            c_width: i32,
            c_escapement: i32,
            c_orientation: i32,
            c_weight: i32,
            b_italic: DWORD,
            b_underline: DWORD,
            b_strike_out: DWORD,
            i_char_set: DWORD,
            i_out_precision: DWORD,
            i_clip_precision: DWORD,
            i_quality: DWORD,
            i_pitch_and_family: DWORD,
            psz_face_name: *const u16,
        ) -> HFONT;
        pub fn GetStockObject(i: i32) -> isize;
        pub fn DeleteObject(ho: isize) -> BOOL;
        pub fn CreateSolidBrush(color: DWORD) -> HBRUSH;
        pub fn CreatePen(i_style: i32, c_width: i32, color: DWORD) -> isize;
        pub fn SelectObject(hdc: HDC, h: isize) -> isize;
        pub fn RoundRect(
            hdc: HDC,
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
            width: i32,
            height: i32,
        ) -> BOOL;
        pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
        pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
        pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
        pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
        pub fn SetBkColor(hdc: HDC, color: DWORD) -> DWORD;
        pub fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        pub fn DwmSetWindowAttribute(
            hwnd: HWND,
            dw_attribute: DWORD,
            pv_attribute: *const c_void,
            cb_attribute: DWORD,
        ) -> i32;
    }

    #[link(name = "uxtheme")]
    unsafe extern "system" {
        pub fn SetWindowTheme(
            hwnd: HWND,
            psz_sub_app_name: *const u16,
            psz_sub_id_list: *const u16,
        ) -> i32;
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        pub fn RegOpenKeyExW(
            h_key: HKEY,
            lp_sub_key: *const u16,
            ul_options: DWORD,
            sam_desired: DWORD,
            phk_result: *mut HKEY,
        ) -> i32;
        pub fn RegSetValueExW(
            h_key: HKEY,
            lp_value_name: *const u16,
            reserved: DWORD,
            dw_type: DWORD,
            lp_data: *const u8,
            cb_data: DWORD,
        ) -> i32;
        pub fn RegDeleteValueW(h_key: HKEY, lp_value_name: *const u16) -> i32;
        pub fn RegQueryValueExW(
            h_key: HKEY,
            lp_value_name: *const u16,
            lp_reserved: *mut DWORD,
            lp_type: *mut DWORD,
            lp_data: *mut u8,
            lpcb_data: *mut DWORD,
        ) -> i32;
        pub fn RegCloseKey(h_key: HKEY) -> i32;
    }
}
