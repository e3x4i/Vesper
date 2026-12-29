use super::*;
use windows_sys::Win32::Graphics::{Dwm::DwmSetWindowAttribute, GdiPlus::*};
const BASE: u32 = 0x11121b;
const BAR: u32 = 0x191b28;
const BOX: u32 = 0x272a3c;
const INK: u32 = 0xf5f5fc;
const SUB: u32 = 0xabb1ca;
const LILAC: u32 = 0xc3b4ff;
const PINK: u32 = 0xffb5ac;
const LINKS: [(&str, &str, &str, u32); 4] = [
    ("▶", "YouTube", "https://www.youtube.com/", 0xff9b9f),
    ("W", "Wikipedia", "https://www.wikipedia.org/", INK),
    ("⌘", "GitHub", "https://github.com/", LILAC),
    ("✉", "Gmail", "https://mail.google.com/", 0xa4d7ff),
];
fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | c >> 16
}
fn px(d: i32, n: i32) -> i32 {
    (n * d + 48) / 96
}
unsafe fn font(d: i32, n: i32, weight: i32, face: &str) -> HFONT {
    CreateFontW(
        -px(d, n),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide(face).as_ptr(),
    )
}
#[derive(Default)]
struct Frame {
    d: i32,
    width: i32,
    height: i32,
    tabs: Vec<(String, bool, bool)>,
    at: usize,
    home: bool,
    failed: bool,
    sleep: bool,
    hover: Option<Cmd>,
    img: *mut GpImage,
    token: usize,
    editfont: HFONT,
}
thread_local! {static FRAME:RefCell<Frame>=RefCell::new(Frame{d:96,..Frame::default()});}
impl Frame {
    fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> RECT {
        let p = |n| px(self.d, n);
        RECT {
            left: p(x),
            top: p(y),
            right: p(x + w),
            bottom: p(y + h),
        }
    }
    fn search(&self) -> (i32, i32, i32) {
        let w = (self.width - 68).clamp(280, 540);
        (
            (self.width * 36 / 100 - w / 2).max(25),
            ((self.height + 88) / 2 - 8).max(182),
            w,
        )
    }
    fn strip(&self) -> (usize, i32, usize) {
        let space = (self.width - 100).max(24);
        let count = self.tabs.len().max(1).min((space / 24) as usize);
        let first = (self.at + 1).saturating_sub(count);
        (first, (space / count as i32).min(215), count)
    }
    fn hit(&self, x: i32, y: i32, middle: bool) -> Option<Cmd> {
        let (x, y) = (x * 96 / self.d, y * 96 / self.d);
        let (first, w, count) = self.strip();
        if (4..42).contains(&y) && x >= 48 {
            let i = ((x - 48) / w) as usize;
            if i < count {
                return Some(if middle || (w >= 84 && (x - 48) % w > w - 30) {
                    Cmd::Remove(i + first)
                } else {
                    Cmd::Select(i + first)
                });
            }
            if !middle && x < 48 + w * count as i32 + 38 {
                return Some(Cmd::Add);
            }
        }
        if middle {
            return None;
        }
        if (48..83).contains(&y) {
            return match x {
                6..=41 => Some(Cmd::Back),
                42..=77 => Some(Cmd::Forward),
                78..=113 => Some(Cmd::Reload),
                114..=149 => Some(Cmd::Home),
                _ if x > self.width - 106 => Some(Cmd::Sleep),
                _ if x > self.width - 150 => Some(Cmd::Go),
                _ => Some(Cmd::Address),
            };
        }
        if self.home {
            let (a, b, w) = self.search();
            if (b..b + 54).contains(&y) && (a..a + w).contains(&x) {
                return Some(Cmd::Submit);
            }
            for (i, l) in LINKS.iter().enumerate() {
                let cx = a + w / 2 - 132 + i as i32 * 88;
                if (x - cx).abs() < 40 && (b + 72..b + 146).contains(&y) {
                    return Some(Cmd::Visit(l.2));
                }
            }
        }
        None
    }
    unsafe fn image(&mut self, dc: HDC) {
        if self.img.is_null() {
            let std::result::Result::Ok(exe) = std::env::current_exe() else {
                return;
            };
            let path = exe.with_file_name("night.png");
            GdipLoadImageFromFile(wide(&path.to_string_lossy()).as_ptr(), &mut self.img);
        }
        if self.img.is_null() {
            return;
        }
        let mut g = null_mut();
        if GdipCreateFromHDC(dc, &mut g) != 0 {
            return;
        }
        let r = self.rect(0, 88, self.width + 1, self.height - 87);
        let (w, h) = (r.right, (r.bottom - r.top).max(1));
        let scale = (w as f32 / 1672.).max(h as f32 / 941.);
        let (sw, sh) = ((w as f32 / scale) as i32, (h as f32 / scale) as i32);
        GdipDrawImageRectRectI(
            g,
            self.img,
            0,
            r.top,
            w,
            h,
            (1672 - sw) / 2,
            (941 - sh) / 2,
            sw,
            sh,
            UnitPixel,
            null(),
            0,
            null_mut(),
        );
        GdipDeleteGraphics(g);
    }
    unsafe fn paint(&mut self, h: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let dst = BeginPaint(h, &mut ps);
        let w = px(self.d, self.width + 2);
        let height = px(
            self.d,
            if self.home || self.failed || self.tabs.get(self.at).is_none_or(|t| t.2) {
                self.height + 2
            } else {
                89
            },
        );
        let dc = CreateCompatibleDC(dst);
        let bitmap = CreateCompatibleBitmap(dst, w, height);
        let old = SelectObject(dc, bitmap);
        SetBkMode(dc, TRANSPARENT as i32);
        SelectObject(dc, GetStockObject(NULL_PEN));
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SetDCBrushColor(dc, rgb(BASE));
        PatBlt(dc, 0, 0, w, height, PATCOPY);
        if self.home && ps.rcPaint.bottom > px(self.d, 88) {
            self.image(dc)
        }
        let rect = |x, y, w, h, color, radius| {
            let r = self.rect(x, y, w, h);
            let d = px(self.d, radius * 2);
            SetDCBrushColor(dc, rgb(color));
            RoundRect(dc, r.left, r.top, r.right, r.bottom, d, d);
        };
        let label = |s: &str, x, y, w, h, n, weight, c, left: bool| {
            let face = "Segoe UI";
            let f = font(self.d, n, weight, face);
            let prev = SelectObject(dc, f);
            SetTextColor(dc, rgb(c));
            let mut r = self.rect(x, y, w, h);
            DrawTextW(
                dc,
                wide(s).as_ptr(),
                -1,
                &mut r,
                DT_NOPREFIX
                    | DT_END_ELLIPSIS
                    | DT_SINGLELINE
                    | DT_VCENTER
                    | if left { DT_LEFT } else { DT_CENTER },
            );
            SelectObject(dc, prev);
            DeleteObject(f);
        };
        let glyph = |ch: u16, x, y, w, h, n, c| {
            let f = font(self.d, n, 400, "Segoe MDL2 Assets");
            let prev = SelectObject(dc, f);
            SetTextColor(dc, rgb(c));
            let mut r = self.rect(x, y, w, h);
            DrawTextW(
                dc,
                [ch, 0].as_ptr(),
                1,
                &mut r,
                DT_SINGLELINE | DT_VCENTER | DT_CENTER,
            );
            SelectObject(dc, prev);
            DeleteObject(f);
        };
        let hover = |c| self.hover == Some(c);
        rect(0, 43, self.width + 3, 46, BAR, 0);
        let icon = GetClassLongPtrW(h, GCLP_HICON) as HICON;
        DrawIconEx(
            dc,
            px(self.d, 12),
            px(self.d, 10),
            icon,
            px(self.d, 24),
            px(self.d, 24),
            0,
            null_mut(),
            DI_NORMAL,
        );
        let (first, tw, count) = self.strip();
        for (i, (title, sleep, loading)) in self.tabs.iter().enumerate().skip(first).take(count) {
            let x = 48 + (i - first) as i32 * tw;
            let selected = i == self.at;
            if selected || hover(Cmd::Select(i)) || hover(Cmd::Remove(i)) {
                rect(x, 5, tw - 2, 34, if selected { BOX } else { BAR }, 8)
            }
            if selected {
                rect(x + 6, 37, tw - 14, 2, LILAC, 1)
            }
            let col = if *sleep {
                SUB
            } else if selected {
                INK
            } else {
                0xc0c5da
            };
            let letter = if title == "New tab" {
                "V".into()
            } else if *sleep {
                "z".into()
            } else if *loading {
                "…".into()
            } else {
                title
                    .chars()
                    .next()
                    .unwrap_or('V')
                    .to_uppercase()
                    .collect::<String>()
            };
            let xx = if tw < 84 { x + (tw - 22) / 2 } else { x + 7 };
            label(
                &letter,
                xx,
                5,
                21,
                32,
                14,
                700,
                if selected { LILAC } else { col },
                false,
            );
            if tw >= 84 {
                label(title, x + 32, 5, tw - 63, 32, 13, 500, col, true);
                glyph(
                    0xe711,
                    x + tw - 29,
                    5,
                    24,
                    32,
                    10,
                    if hover(Cmd::Remove(i)) { PINK } else { SUB },
                );
            }
        }
        let plus = 48 + count as i32 * tw;
        glyph(
            0xe710,
            plus,
            5,
            37,
            34,
            15,
            if hover(Cmd::Add) { LILAC } else { INK },
        );
        let loading = self.tabs.get(self.at).is_some_and(|t| t.2);
        for (i, (cmd, ic)) in [
            (Cmd::Back, 0xe72b),
            (Cmd::Forward, 0xe72a),
            (Cmd::Reload, if loading { 0xe711 } else { 0xe72c }),
            (Cmd::Home, 0xe80f),
        ]
        .iter()
        .enumerate()
        {
            let x = 7 + i as i32 * 36;
            if hover(*cmd) {
                rect(x + 1, 50, 32, 31, BOX, 6)
            }
            glyph(
                *ic,
                x,
                48,
                34,
                35,
                16,
                if hover(*cmd) { LILAC } else { INK },
            );
        }
        rect(154, 49, self.width - 264, 34, BOX, 11);
        glyph(0xe721, 154, 49, 35, 34, 14, SUB);
        glyph(0xe72a, self.width - 147, 49, 33, 34, 14, LILAC);
        if hover(Cmd::Sleep) {
            rect(self.width - 104, 49, 98, 34, BOX, 8)
        }
        glyph(
            0xe708,
            self.width - 104,
            49,
            31,
            34,
            14,
            if self.sleep { LILAC } else { SUB },
        );
        label(
            if self.sleep { "Sleep on" } else { "Sleep off" },
            self.width - 74,
            49,
            70,
            34,
            13,
            600,
            if self.sleep { LILAC } else { SUB },
            true,
        );
        if self.home {
            let (x, y, w) = self.search();
            let center = x + w / 2;
            label("V E S P E R", x, y - 105, w, 62, 40, 600, INK, false);
            label(
                "R U S T    /    E X P E R I M E N T A L",
                x,
                y - 46,
                w,
                24,
                11,
                600,
                LILAC,
                false,
            );
            rect(x, y, w, 54, BOX, 17);
            glyph(0xe721, x + 3, y, 48, 54, 18, LILAC);
            rect(
                x + w - 46,
                y + 8,
                38,
                38,
                if hover(Cmd::Submit) { PINK } else { LILAC },
                12,
            );
            glyph(0xe72a, x + w - 46, y + 8, 38, 38, 16, BASE);
            for (i, (symbol, name, url, color)) in LINKS.iter().enumerate() {
                let cx = center - 132 + i as i32 * 88;
                rect(
                    cx - 23,
                    y + 78,
                    46,
                    44,
                    if hover(Cmd::Visit(url)) {
                        0x444863
                    } else {
                        BAR
                    },
                    14,
                );
                label(symbol, cx - 22, y + 78, 44, 42, 18, 600, *color, false);
                label(name, cx - 43, y + 124, 86, 24, 12, 500, INK, false);
            }
        }
        if self.failed {
            label(
                "WebView2 failed. Press F5 to retry.",
                0,
                self.height / 2,
                self.width,
                52,
                18,
                500,
                PINK,
                false,
            )
        }
        BitBlt(dst, 0, 0, w, height, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(h, &ps);
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            FRAME.with(|f| f.borrow_mut().paint(h));
            return 0;
        }
        WM_COMMAND if (w >> 16) as u32 == EN_KILLFOCUS => send(Event::RestoreAddress),
        WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            SetTextColor(dc, rgb(INK));
            SetBkColor(dc, rgb(BOX));
            SetDCBrushColor(dc, rgb(BOX));
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(l as *mut MINMAXINFO);
            let d = GetDpiForWindow(h) as i32;
            info.ptMinTrackSize = POINT {
                x: px(d, 570),
                y: px(d, 455),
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
        WM_MOVE => send(Event::Move),
        WM_TIMER => send(Event::Tick),
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_MBUTTONUP => {
            let cmd = FRAME.with(|f| {
                f.borrow()
                    .hit(l as i16 as i32, (l >> 16) as i16 as i32, m == WM_MBUTTONUP)
            });
            if m == WM_MOUSEMOVE {
                FRAME.with(|f| {
                    let mut s = f.borrow_mut();
                    if s.hover != cmd {
                        s.hover = cmd;
                        InvalidateRect(h, null(), 0);
                    }
                });
                if cmd.is_some() {
                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                }
            } else if let Some(c) = cmd {
                send(Event::Command(c))
            }
            return 0;
        }
        WM_CLOSE => {
            send(Event::Exit);
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(h, m, w, l)
}
pub struct Window {
    pub h: HWND,
    pub address: HWND,
    pub search: HWND,
}
impl Window {
    pub unsafe fn new() -> Self {
        let inst = GetModuleHandleW(null());
        let class = w!("VesperRustWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst,
            lpszClassName: class,
            hIcon: LoadIconW(inst, 1 as _),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            0,
            class,
            w!("Vesper Rust"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1280.min(GetSystemMetrics(SM_CXSCREEN) * 9 / 10),
            840.min(GetSystemMetrics(SM_CYSCREEN) * 9 / 10),
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        assert!(!h.is_null());
        DwmSetWindowAttribute(h, 20, &1u32 as *const _ as _, 4);
        DwmSetWindowAttribute(h, 35, &rgb(BASE) as *const _ as _, 4);
        let create = |placeholder: &str| {
            let edit = CreateWindowExW(
                0,
                w!("EDIT"),
                null(),
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32,
                0,
                0,
                0,
                0,
                h,
                null_mut(),
                inst,
                null(),
            );
            SendMessageW(edit, EM_SETLIMITTEXT, 16384, 0);
            SendMessageW(
                edit,
                EM_SETCUEBANNER,
                1,
                wide(placeholder).as_ptr() as isize,
            );
            edit
        };
        FRAME.with(|f| {
            let mut f = f.borrow_mut();
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                ..Default::default()
            };
            GdiplusStartup(&mut f.token, &input, null_mut());
        });
        SetTimer(h, 1, 15000, None);
        Self {
            h,
            address: create("Search or enter an address"),
            search: create("Search Google or type a URL"),
        }
    }
    pub unsafe fn layout(&self, home: bool) -> windows::Win32::Foundation::RECT {
        let mut r = RECT::default();
        GetClientRect(self.h, &mut r);
        let d = GetDpiForWindow(self.h).max(96) as i32;
        let (a, b, newfont, old) = FRAME.with(|f| {
            let mut f = f.borrow_mut();
            let old = f.editfont;
            let change = f.d != d || old.is_null();
            if change {
                f.editfont = font(d, 15, 400, "Segoe UI");
            }
            f.d = d;
            f.width = (r.right * 96 / d).max(400);
            f.height = (r.bottom * 96 / d).max(350);
            let (x, y, w) = f.search();
            (
                f.rect(190, 56, f.width - 339, 22),
                f.rect(x + 48, y + 17, w - 102, 22),
                if change { f.editfont } else { null_mut() },
                old,
            )
        });
        for (h, bounds) in [(self.address, a), (self.search, b)] {
            if !newfont.is_null() {
                SendMessageW(h, WM_SETFONT, newfont as usize, 0);
            }
            MoveWindow(
                h,
                bounds.left,
                bounds.top,
                bounds.right - bounds.left,
                bounds.bottom - bounds.top,
                1,
            );
        }
        if !newfont.is_null() && !old.is_null() {
            DeleteObject(old);
        }
        ShowWindow(self.search, if home { SW_SHOWNA } else { SW_HIDE });
        let top = px(d, 88);
        windows::Win32::Foundation::RECT {
            left: 0,
            top,
            right: r.right.max(1),
            bottom: r.bottom.max(top + 1),
        }
    }
    pub unsafe fn refresh(&self, tabs: &[Tab], at: usize, sleep: bool) {
        FRAME.with(|f| {
            let mut f = f.borrow_mut();
            f.at = at;
            f.sleep = sleep;
            f.home = tabs[at].url.is_empty();
            f.failed = tabs[at].failed;
            if !f.home && !f.img.is_null() {
                GdipDisposeImage(f.img);
                f.img = null_mut();
            }
            f.tabs = tabs
                .iter()
                .map(|t| {
                    let title = if t.url.is_empty() {
                        "New tab"
                    } else if t.title.is_empty() {
                        &t.url
                    } else {
                        &t.title
                    };
                    (title.chars().take(90).collect(), t.asleep, t.loading)
                })
                .collect();
        });
        InvalidateRect(self.h, null(), 0);
    }
    pub unsafe fn focus_address(&self, select: bool) {
        SetFocus(self.address);
        if select {
            SendMessageW(self.address, EM_SETSEL, 0, -1);
        }
    }
    pub unsafe fn set_url(&self, url: &str) {
        SetWindowTextW(self.address, wide(url).as_ptr());
    }
    pub unsafe fn clear_search(&self) {
        SetWindowTextW(self.search, w!(""));
    }
    pub unsafe fn input(&self, address: bool) -> String {
        let h = if !address
            && (GetFocus() == self.search
                || GetWindowTextLengthW(self.search) > 0 && GetFocus() != self.address)
        {
            self.search
        } else {
            self.address
        };
        let mut s = vec![0; GetWindowTextLengthW(h) as usize + 1];
        let n = GetWindowTextW(h, s.as_mut_ptr(), s.len() as i32);
        String::from_utf16_lossy(&s[..n as usize])
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            FRAME.with(|f| {
                let f = f.borrow();
                if !f.img.is_null() {
                    GdipDisposeImage(f.img);
                }
                if !f.editfont.is_null() {
                    DeleteObject(f.editfont);
                }
                if f.token != 0 {
                    GdiplusShutdown(f.token);
                }
            });
        }
    }
}
