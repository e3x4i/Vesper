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
        Graphics::{Dwm::*, Gdi::*, GdiPlus::*},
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

pub unsafe fn capture_page_jpg(hwnd: HWND, top: i32, out_path: &std::path::Path) -> bool {
    use std::sync::OnceLock;
    static GDIPLUS: OnceLock<bool> = OnceLock::new();
    let gp_ok = *GDIPLUS.get_or_init(|| {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        GdiplusStartup(&mut token, &input, null_mut()) == 0
    });
    if !gp_ok {
        return false;
    }

    let mut rc = RECT::default();
    if GetClientRect(hwnd, &mut rc) == 0 {
        return false;
    }
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let page_h = h - top;
    if w <= 0 || page_h <= 0 {
        return false;
    }

    let screen_dc = GetDC(null_mut());
    if screen_dc.is_null() {
        return false;
    }
    let full_dc = CreateCompatibleDC(screen_dc);
    let full_bmp = CreateCompatibleBitmap(screen_dc, w, h);
    let crop_dc = CreateCompatibleDC(screen_dc);
    let crop_bmp = CreateCompatibleBitmap(screen_dc, w, page_h);
    if full_dc.is_null() || full_bmp.is_null() || crop_dc.is_null() || crop_bmp.is_null() {
        if !full_bmp.is_null() { DeleteObject(full_bmp as _); }
        if !crop_bmp.is_null() { DeleteObject(crop_bmp as _); }
        if !full_dc.is_null() { DeleteDC(full_dc); }
        if !crop_dc.is_null() { DeleteDC(crop_dc); }
        ReleaseDC(null_mut(), screen_dc);
        return false;
    }

    let old_full = SelectObject(full_dc, full_bmp as _);
    #[link(name = "user32")]
    extern "system" {
        fn PrintWindow(hwnd: HWND, hdcblt: HDC, nflags: u32) -> i32;
    }
    let mut captured = PrintWindow(hwnd, full_dc, PW_RENDERFULLCONTENT) != 0;
    if !captured {
        let mut pt = POINT { x: 0, y: 0 };
        if ClientToScreen(hwnd, &mut pt) != 0 {
            captured = BitBlt(full_dc, 0, 0, w, h, screen_dc, pt.x, pt.y, SRCCOPY) != 0;
        }
    }

    let mut saved = false;
    if captured {
        let old_crop = SelectObject(crop_dc, crop_bmp as _);
        let blt = BitBlt(crop_dc, 0, 0, w, page_h, full_dc, 0, top, SRCCOPY) != 0;
        SelectObject(crop_dc, old_crop);
        if blt {
            let mut gp_bmp: *mut GpBitmap = null_mut();
            if GdipCreateBitmapFromHBITMAP(crop_bmp, null_mut(), &mut gp_bmp) == 0 && !gp_bmp.is_null() {
                // Built-in Windows GDI+ image/jpeg encoder CLSID
                let jpeg_clsid = windows_sys::core::GUID {
                    data1: 0x557cf401,
                    data2: 0x1a04,
                    data3: 0x11d3,
                    data4: [0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e],
                };
                let wpath = wide(&out_path.to_string_lossy());
                saved = GdipSaveImageToFile(gp_bmp as *mut GpImage, wpath.as_ptr(), &jpeg_clsid, null()) == 0;
                GdipDisposeImage(gp_bmp as *mut GpImage);
            }
        }
    }

    SelectObject(full_dc, old_full);
    DeleteObject(full_bmp as _);
    DeleteObject(crop_bmp as _);
    DeleteDC(full_dc);
    DeleteDC(crop_dc);
    ReleaseDC(null_mut(), screen_dc);
    saved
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
        WM_MOVE => send(Event::PopupBlur),
        WM_SIZE => send(Event::Layout),
        WM_TIMER => send(Event::Timer(w)),
        WM_CLOSE => {
            send(Event::CloseRequest);
            return 0;
        }
        WM_COPYDATA => {
            #[repr(C)]
            struct CopyData {
                dw_data: usize,
                cb_data: u32,
                lp_data: *const u8,
            }
            if l != 0 {
                let cd = &*(l as *const CopyData);
                if cd.dw_data == 0x5653_5055 && cd.cb_data > 0 && cd.cb_data <= 8192 && !cd.lp_data.is_null() {
                    let slice = std::slice::from_raw_parts(cd.lp_data, cd.cb_data as usize);
                    if let std::result::Result::Ok(url) = std::str::from_utf8(slice) {
                        send(Event::OpenUrl(url.to_string()));
                    }
                }
            }
            return 1;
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

unsafe extern "system" fn popup_proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        WM_ACTIVATE if (w & 0xFFFF) == 0 => {
            send(Event::PopupBlur);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

pub struct PopupWin {
    pub h: HWND,
}

impl PopupWin {
    pub unsafe fn new(owner: HWND) -> Self {
        let inst = GetModuleHandleW(null());
        let cls = w!("VesperPopup");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(popup_proc),
            hInstance: inst,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: cls,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            cls,
            w!(""),
            WS_POPUP | WS_CLIPCHILDREN,
            -2000,
            -2000,
            332,
            520,
            owner,
            null_mut(),
            inst,
            null(),
        );
        if !h.is_null() {
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(
                h,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark as *const _ as _,
                4,
            );
            // DWMWCP_ROUND = 2 (Windows 11 native rounded corners + shadow)
            let round: i32 = 2;
            let _ = DwmSetWindowAttribute(h, 33, &round as *const _ as _, 4);
        }
        Self { h }
    }

    pub unsafe fn show_at(&self, x: i32, y: i32, w: i32, h: i32) {
        if self.h.is_null() {
            return;
        }
        SetWindowPos(
            self.h,
            HWND_TOP,
            x,
            y,
            w.max(1),
            h.max(1),
            SWP_SHOWWINDOW,
        );
        SetForegroundWindow(self.h);
    }

    pub unsafe fn show_noactivate(&self, x: i32, y: i32, w: i32, h: i32) {
        if self.h.is_null() {
            return;
        }
        SetWindowPos(
            self.h,
            HWND_TOP,
            x,
            y,
            w.max(1),
            h.max(1),
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );
    }

    pub unsafe fn resize_at(&self, x: i32, y: i32, w: i32, h: i32) {
        if self.h.is_null() {
            return;
        }
        SetWindowPos(
            self.h,
            HWND_TOP,
            x,
            y,
            w.max(1),
            h.max(1),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    pub unsafe fn hide(&self) {
        if !self.h.is_null() {
            ShowWindow(self.h, SW_HIDE);
        }
    }
}

static CRASH_LOG_PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
static TRACE_RING: std::sync::Mutex<std::collections::VecDeque<String>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

pub fn trace_event(msg: &str) {
    if let std::result::Result::Ok(mut q) = TRACE_RING.lock() {
        if q.len() >= 24 {
            q.pop_front();
        }
        q.push_back(msg.to_string());
    }
}

#[repr(C)]
struct ExceptionRecordMini {
    exception_code: u32,
    exception_flags: u32,
    exception_record: *mut core::ffi::c_void,
    exception_address: *mut core::ffi::c_void,
}

#[repr(C)]
struct ExceptionPointersMini {
    exception_record: *mut ExceptionRecordMini,
    context_record: *mut core::ffi::c_void,
}

#[link(name = "kernel32")]
extern "system" {
    fn AddVectoredExceptionHandler(
        first: u32,
        handler: unsafe extern "system" fn(*mut ExceptionPointersMini) -> i32,
    ) -> *mut core::ffi::c_void;
    fn RtlCaptureStackBackTrace(
        frames_to_skip: u32,
        frames_to_capture: u32,
        back_trace: *mut *mut core::ffi::c_void,
        back_trace_hash: *mut u32,
    ) -> u16;
    fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut *mut core::ffi::c_void) -> i32;
    fn GetModuleFileNameW(module: *mut core::ffi::c_void, buf: *mut u16, size: u32) -> u32;
    fn GetCurrentThreadId() -> u32;
}

unsafe extern "system" fn crash_veh(ep: *mut ExceptionPointersMini) -> i32 {
    if ep.is_null() || (*ep).exception_record.is_null() {
        return 0;
    }
    let rec = &*(*ep).exception_record;
    let code = rec.exception_code;
    if code != 0x8000_0003 && code != 0xC000_0005 && code != 0xC000_0409 && code != 0xC000_001D {
        return 0;
    }
    let Some(path) = CRASH_LOG_PATH.get() else {
        return 0;
    };
    let mut out = format!(
        "CRASH code=0x{code:08X} addr={:?} tid={}\n",
        rec.exception_address,
        GetCurrentThreadId()
    );
    let mut frames = [null_mut(); 28];
    let n = RtlCaptureStackBackTrace(0, frames.len() as u32, frames.as_mut_ptr(), null_mut()) as usize;
    for (idx, &addr) in frames[..n].iter().enumerate() {
        let mut hmod: *mut core::ffi::c_void = null_mut();
        if GetModuleHandleExW(6, addr as *const u16, &mut hmod) != 0 && !hmod.is_null() {
            let mut name_buf = [0u16; 260];
            let len = GetModuleFileNameW(hmod, name_buf.as_mut_ptr(), name_buf.len() as u32) as usize;
            let full = String::from_utf16_lossy(&name_buf[..len]);
            let base = full.rsplit('\\').next().unwrap_or(&full);
            let rva = (addr as usize).saturating_sub(hmod as usize);
            out.push_str(&format!("  #{idx:02} {base}+0x{rva:X}\n"));
        } else {
            out.push_str(&format!("  #{idx:02} {addr:?}\n"));
        }
    }
    if let std::result::Result::Ok(q) = TRACE_RING.try_lock() {
        out.push_str("Recent events:\n");
        for line in q.iter() {
            out.push_str("  - ");
            out.push_str(line);
            out.push('\n');
        }
    }
    let _ = std::fs::write(path, out);
    0 // EXCEPTION_CONTINUE_SEARCH
}

pub unsafe fn install_crash_logger(path: PathBuf) {
    let _ = CRASH_LOG_PATH.set(path);
    AddVectoredExceptionHandler(1, crash_veh);
}

pub unsafe fn send_url_to_existing(hwnd: HWND, url: &str) {
    #[repr(C)]
    struct CopyData {
        dw_data: usize,
        cb_data: u32,
        lp_data: *const u8,
    }
    let bytes = url.as_bytes();
    let cd = CopyData {
        dw_data: 0x5653_5055,
        cb_data: bytes.len().min(8192) as u32,
        lp_data: bytes.as_ptr(),
    };
    SendMessageW(hwnd, WM_COPYDATA, 0, &cd as *const CopyData as isize);
}

pub unsafe fn copy_to_clipboard(hwnd: HWND, text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(h: HWND) -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(fmt: u32, hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u16;
        fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
    }
    let w = wide(text);
    if OpenClipboard(hwnd) == 0 {
        return;
    }
    EmptyClipboard();
    let hmem = GlobalAlloc(0x0002, w.len() * 2); // GMEM_MOVEABLE
    if !hmem.is_null() {
        let ptr = GlobalLock(hmem);
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(w.as_ptr(), ptr, w.len());
            GlobalUnlock(hmem);
            SetClipboardData(13, hmem); // CF_UNICODETEXT
        }
    }
    CloseClipboard();
}

pub unsafe fn register_default_browser() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let std::result::Result::Ok(exe) = std::env::current_exe() else { return };
    let exe_s = exe.to_string_lossy().to_string();
    let cmd_val = format!("\"{exe_s}\" \"%1\"");
    let icon_val = format!("{exe_s},0");
    let ops: &[(&str, &str, &str)] = &[
        (r"HKCU\Software\Classes\VesperURL", "", "Vesper HTML Document"),
        (r"HKCU\Software\Classes\VesperURL", "URL Protocol", ""),
        (r"HKCU\Software\Classes\VesperURL\DefaultIcon", "", &icon_val),
        (r"HKCU\Software\Classes\VesperURL\shell\open\command", "", &cmd_val),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper", "", "Vesper"),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\DefaultIcon", "", &icon_val),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\shell\open\command", "", &cmd_val),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\Capabilities", "ApplicationName", "Vesper"),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\Capabilities", "ApplicationDescription", "Vesper Web Browser"),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\Capabilities\URLAssociations", "http", "VesperURL"),
        (r"HKCU\Software\Clients\StartMenuInternet\Vesper\Capabilities\URLAssociations", "https", "VesperURL"),
        (r"HKCU\Software\RegisteredApplications", "Vesper", r"Software\Clients\StartMenuInternet\Vesper\Capabilities"),
    ];
    for (key, name, val) in ops {
        let mut c = std::process::Command::new("reg.exe");
        c.creation_flags(CREATE_NO_WINDOW).args(["add", key]);
        if name.is_empty() {
            c.arg("/ve");
        } else {
            c.args(["/v", name]);
        }
        let _ = c.args(["/t", "REG_SZ", "/d", val, "/f"]).status();
    }
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: HWND,
            op: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }
    ShellExecuteW(null_mut(), w!("open"), w!("ms-settings:defaultapps"), null(), null(), 1);
}
