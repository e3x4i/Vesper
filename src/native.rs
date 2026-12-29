use crate::{send, Event};
use std::{
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::MARGINS,
            Controls::Dialogs::{
                GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
                OPENFILENAMEW,
            },
            HiDpi::*,
            WindowsAndMessaging::*,
        },
    },
};

const WM_TRAY: u32 = WM_APP + 10;
pub const WM_WAKE_TRAY: u32 = WM_APP + 11;
const TRAY_ID: u32 = 1;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub unsafe fn dpi(h: HWND) -> i32 {
    GetDpiForWindow(h).max(96) as i32
}

pub unsafe fn pick_image(owner: HWND) -> Option<PathBuf> {
    let mut buf = [0u16; 4096];
    let filter: Vec<u16> = "Images (*.png;*.jpg;*.jpeg;*.gif)\0*.png;*.jpg;*.jpeg;*.gif\0\0"
        .encode_utf16()
        .collect();
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    } else {
        None
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        WM_NCCALCSIZE if w != 0 => {
            if IsZoomed(h) != 0 && GetWindowLongW(h, GWL_STYLE) as u32 & WS_THICKFRAME != 0 {
                let r = &mut *(l as *mut RECT);
                let size = GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi(h) as u32)
                    + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi(h) as u32);
                r.left += size;
                r.right -= size;
                r.top += size;
                r.bottom -= size;
            }
            return 0;
        }
        WM_NCHITTEST
            if IsZoomed(h) == 0 && GetWindowLongW(h, GWL_STYLE) as u32 & WS_THICKFRAME != 0 =>
        {
            let mut r = RECT::default();
            GetWindowRect(h, &mut r);
            let x = l as i16 as i32;
            let y = (l >> 16) as i16 as i32;
            let d = dpi(h) * 6 / 96;
            return match (
                x - r.left < d,
                r.right - x <= d,
                y - r.top < d,
                r.bottom - y <= d,
            ) {
                (true, _, true, _) => HTTOPLEFT,
                (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT,
                (_, true, _, true) => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT,
                (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP,
                (_, _, _, true) => HTBOTTOM,
                _ => HTCLIENT,
            } as isize;
        }
        WM_GETMINMAXINFO => {
            let p = &mut *(l as *mut MINMAXINFO);
            p.ptMinTrackSize = POINT {
                x: 790 * dpi(h) / 96,
                y: 500 * dpi(h) / 96,
            };
            return 0;
        }
        WM_DPICHANGED => {
            let r = *(l as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            send(Event::Layout);
        }
        WM_SIZE => send(Event::Layout),
        WM_TIMER => send(Event::Timer(w)),
        WM_CLOSE => {
            send(Event::CloseRequest);
            return 0;
        }
        x if x == WM_APP + 1 => {
            crate::drain_events();
            return 0;
        }
        x if x == WM_APP + 3 => send(Event::Notice(
            "Profile could not be saved. Check free disk space.".into(),
        )),
        x if x == WM_WAKE_TRAY => {
            send(Event::TrayOpen);
            return 0;
        }
        x if x == WM_TRAY => {
            let ev = (l as u32) & 0xFFFF;
            if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                send(Event::TrayOpen);
            } else if ev == WM_RBUTTONUP {
                let menu = CreatePopupMenu();
                if !menu.is_null() {
                    AppendMenuW(menu, MF_STRING, 1, w!("Open VESPER"));
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    AppendMenuW(menu, MF_STRING, 2, w!("Exit"));
                    let mut pt = POINT::default();
                    GetCursorPos(&mut pt);
                    SetForegroundWindow(h);
                    let cmd = TrackPopupMenu(
                        menu,
                        TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                        pt.x,
                        pt.y,
                        0,
                        h,
                        null(),
                    );
                    DestroyMenu(menu);
                    if cmd == 1 {
                        send(Event::TrayOpen);
                    } else if cmd == 2 {
                        send(Event::Quit);
                    }
                }
            }
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

pub struct Window {
    pub h: HWND,
    pub full: bool,
    tray: bool,
    before: WINDOWPLACEMENT,
}

fn dll_instance() -> HMODULE {
    unsafe {
        let h = GetModuleHandleW(w!("VesperCEF.dll"));
        if !h.is_null() {
            h
        } else {
            GetModuleHandleW(null())
        }
    }
}

impl Window {
    pub unsafe fn new() -> Self {
        let inst = dll_instance();
        let name = w!("VesperCef050Window");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst,
            lpszClassName: name,
            hIcon: LoadIconW(inst, 1 as _),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: CreateSolidBrush(0x00241F1D),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut r = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0);
        let scale = GetDpiForSystem().max(96) as i32;
        let x = r.right - r.left;
        let y = r.bottom - r.top;
        let w = (1340 * scale / 96).min(x * 94 / 100);
        let height = (820 * scale / 96).min(y * 94 / 100);
        let h = CreateWindowExW(
            0,
            name,
            w!("Vesper"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            r.left + (x - w) / 2,
            r.top + (y - height) / 2,
            w,
            height,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        assert!(!h.is_null());
        DwmSetWindowAttribute(h, 20, &1u32 as *const _ as _, 4);
        DwmSetWindowAttribute(h, 33, &2u32 as *const _ as _, 4);
        let margins = MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 0,
            cyBottomHeight: 1,
        };
        DwmExtendFrameIntoClientArea(h, &margins);
        SetWindowPos(
            h,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
        );
        SetTimer(h, 1, 15000, None);
        Self {
            h,
            full: false,
            tray: false,
            before: WINDOWPLACEMENT::default(),
        }
    }

    pub unsafe fn tray_add(&mut self) {
        if self.tray {
            return;
        }
        let inst = dll_instance();
        let icon = LoadIconW(inst, 1 as _);
        let mut tip = [0u16; 128];
        for (i, ch) in "VESPER".encode_utf16().enumerate() {
            tip[i] = ch;
        }
        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: windows::Win32::Foundation::HWND(self.h),
            uID: TRAY_ID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: windows::Win32::UI::WindowsAndMessaging::HICON(icon),
            szTip: tip,
            ..Default::default()
        };
        if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            self.tray = true;
        }
    }

    pub unsafe fn tray_remove(&mut self) {
        if !self.tray {
            return;
        }
        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: windows::Win32::Foundation::HWND(self.h),
            uID: TRAY_ID,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        self.tray = false;
    }

    pub unsafe fn maximize(&self) {
        if !self.full {
            ShowWindow(
                self.h,
                if IsZoomed(self.h) != 0 {
                    SW_RESTORE
                } else {
                    SW_MAXIMIZE
                },
            );
        }
    }

    pub unsafe fn fullscreen(&mut self, on: bool) {
        if self.full == on {
            return;
        }
        self.full = on;
        if on {
            self.before.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
            GetWindowPlacement(self.h, &mut self.before);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut mi);
            let r = mi.rcMonitor;
            SetWindowLongW(
                self.h,
                GWL_STYLE,
                (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN) as i32,
            );
            SetWindowPos(
                self.h,
                HWND_TOP,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED,
            );
        } else {
            SetWindowLongW(
                self.h,
                GWL_STYLE,
                (WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN) as i32,
            );
            SetWindowPlacement(self.h, &self.before);
            SetWindowPos(
                self.h,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOSIZE | SWP_NOMOVE,
            );
        }
    }
}
