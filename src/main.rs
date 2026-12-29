#![windows_subsystem = "windows"]
#[cfg(feature = "bench")]
mod bench;
mod ui;
mod web;
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use web::View;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    Add,
    Close,
    Reopen,
    Back,
    Forward,
    Reload,
    Home,
    Address,
    Next(bool),
    Select(usize),
    Remove(usize),
    Sleep,
    Submit,
    Escape,
    Visit(&'static str),
    Go,
}
enum Event {
    Environment(Option<ICoreWebView2Environment>),
    Ready(u64, Option<ICoreWebView2Controller>),
    Start(u64, u64),
    End(u64, u64),
    Info(u64),
    Popup(u64, String),
    Slept(u64, bool),
    Failed(u64),
    Command(Cmd),
    Layout,
    Move,
    RestoreAddress,
    Tick,
    Notice(&'static str),
    Exit,
}
// WebView2 and the Win32 window share the STA. Never mutate the tab list inside
// a COM callback or a nested window message.
thread_local! {
    static WINDOW:std::cell::Cell<HWND>=const {std::cell::Cell::new(null_mut())};
    static EVENTS:RefCell<VecDeque<Event>>=RefCell::new(VecDeque::new());
}
fn send(e: Event) {
    let wake = EVENTS.with(|q| {
        let mut q = q.borrow_mut();
        let empty = q.is_empty();
        q.push_back(e);
        empty
    });
    if wake {
        WINDOW.with(|h| unsafe {
            if !h.get().is_null() {
                PostMessageW(h.get(), WM_APP + 2, 0, 0);
            }
        });
    }
}
unsafe fn shortcut(k: u32) -> Option<Cmd> {
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let alt = GetKeyState(VK_MENU as i32) < 0;
    if ctrl && !alt {
        match k {
            84 => Some(if shift { Cmd::Reopen } else { Cmd::Add }),
            87 | 115 => Some(Cmd::Close),
            76 => Some(Cmd::Address),
            82 => Some(Cmd::Reload),
            9 => Some(Cmd::Next(shift)),
            49..=56 => Some(Cmd::Select(k as usize - 49)),
            57 => Some(Cmd::Select(usize::MAX)),
            _ => None,
        }
    } else if alt && !ctrl {
        match k {
            37 => Some(Cmd::Back),
            39 => Some(Cmd::Forward),
            36 => Some(Cmd::Home),
            _ => None,
        }
    } else if k == 116 {
        Some(Cmd::Reload)
    } else {
        None
    }
}

struct Tab {
    id: u64,
    url: String,
    title: String,
    view: Option<View>,
    creating: bool,
    loading: bool,
    nav: Option<u64>,
    last: Instant,
    asleep: bool,
    pending: bool,
    failed: bool,
}
impl Tab {
    fn blank(id: u64) -> Self {
        Self {
            id,
            url: String::new(),
            title: String::new(),
            view: None,
            creating: false,
            loading: false,
            nav: None,
            last: Instant::now(),
            asleep: false,
            pending: false,
            failed: false,
        }
    }
    unsafe fn wake(&mut self) {
        if self.asleep || self.pending {
            if let Some(v) = &self.view {
                v.resume()
            }
        }
        self.asleep = false;
        self.last = Instant::now();
    }
}
struct App {
    ui: ui::Window,
    tabs: Vec<Tab>,
    at: usize,
    seq: u64,
    closed: VecDeque<String>,
    env: Option<ICoreWebView2Environment>,
    broken: bool,
    exit: bool,
    auto_sleep: bool,
}
impl App {
    fn cur(&self) -> &Tab {
        &self.tabs[self.at]
    }
    fn index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }
    unsafe fn refresh(&self) {
        self.ui.refresh(&self.tabs, self.at, self.auto_sleep);
    }
    unsafe fn layout(&self) {
        let t = self.cur();
        let home = t.url.is_empty();
        let b = self.ui.layout(home);
        if let Some(v) = &t.view {
            let _ = v.controller.SetBounds(b);
            let _ = v.controller.SetIsVisible(!home && IsIconic(self.ui.h) == 0);
        }
        self.refresh()
    }
    unsafe fn prepare(&mut self, i: usize) {
        let Some(e) = &self.env else { return };
        let t = &mut self.tabs[i];
        if t.view.is_some() || t.creating || t.failed {
            return;
        }
        t.creating = true;
        if web::create(e, self.ui.h, t.id).is_err() {
            send(Event::Failed(t.id));
        }
    }
    unsafe fn deactivate(&mut self) {
        let t = &mut self.tabs[self.at];
        t.last = Instant::now();
        if let Some(v) = &t.view {
            let _ = v.controller.SetIsVisible(false);
            if !t.loading && !t.url.is_empty() {
                v.memory_hint(true);
            }
        }
        if t.url.is_empty() {
            // Invalidate pending controller callbacks when discarding a spare.
            self.seq += 1;
            *t = Tab::blank(self.seq);
        }
    }
    unsafe fn show_current(&mut self) {
        self.tabs[self.at].wake();
        if let Some(v) = &self.cur().view {
            v.memory_hint(false);
        }
        self.ui.set_url(&self.cur().url);
        self.ui.clear_search();
        self.prepare(self.at);
        self.layout();
        if cfg!(feature = "bench") {
            return;
        }
        if self.cur().url.is_empty() {
            self.ui.focus_address(false)
        } else if let Some(v) = &self.cur().view {
            v.focus()
        }
    }
    unsafe fn select(&mut self, i: usize) {
        if i >= self.tabs.len() || i == self.at {
            return;
        }
        self.deactivate();
        self.at = i;
        self.show_current()
    }
    unsafe fn add(&mut self) {
        self.deactivate();
        self.seq += 1;
        self.at = self.tabs.len();
        self.tabs.push(Tab::blank(self.seq));
        self.show_current()
    }
    unsafe fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let current = i == self.at;
        let t = self.tabs.remove(i);
        if !t.url.is_empty() {
            self.closed.push_front(t.url);
            self.closed.truncate(24);
        }
        if self.tabs.is_empty() {
            self.exit = true;
            return;
        }
        if i < self.at || self.at == self.tabs.len() {
            self.at -= 1
        }
        if current {
            self.show_current()
        } else {
            self.refresh()
        }
    }
    unsafe fn navigate(&mut self, s: &str) {
        let Some(url) = web::resolve(s) else {
            send(Event::Notice(
                "Enter an HTTP or HTTPS address, or a search term.",
            ));
            return;
        };
        if self.broken {
            send(Event::Notice(
                "WebView2 could not start. Check the Edge WebView2 Runtime and relaunch.",
            ));
            return;
        }
        self.ui.set_url(&url);
        if !cfg!(feature = "bench") {
            SetFocus(self.ui.h);
        }
        let t = &mut self.tabs[self.at];
        t.url = url;
        t.loading = true;
        t.title.clear();
        t.failed = false;
        t.last = Instant::now();
        if let Some(v) = &t.view {
            if !v.navigate(&t.url) {
                send(Event::Failed(t.id));
            }
        }
        self.prepare(self.at);
        self.layout();
        if !cfg!(feature = "bench") {
            if let Some(v) = &self.cur().view {
                v.focus();
            }
        }
    }
    unsafe fn sleep(&mut self, manual: bool) {
        for (i, t) in self.tabs.iter_mut().enumerate() {
            if i == self.at
                || t.loading
                || t.pending
                || t.asleep
                || t.url.is_empty()
                || (!manual && t.last.elapsed() < Duration::from_secs(300))
            {
                continue;
            }
            if let Some(v) = &t.view {
                if !v.active() {
                    t.pending = v.sleep(t.id);
                }
            }
        }
    }
    unsafe fn command(&mut self, c: Cmd) {
        let n = self.tabs.len();
        match c {
            Cmd::Add => self.add(),
            Cmd::Close => self.close(self.at),
            Cmd::Remove(i) => self.close(i),
            Cmd::Reopen => {
                if let Some(s) = self.closed.pop_front() {
                    self.add();
                    self.navigate(&s)
                }
            }
            Cmd::Address => self.ui.focus_address(true),
            Cmd::Next(rev) => self.select((self.at + if rev { n - 1 } else { 1 }) % n),
            Cmd::Select(i) => self.select(if i == usize::MAX { n - 1 } else { i }),
            Cmd::Visit(url) => self.navigate(url),
            Cmd::Go | Cmd::Submit => {
                let s = self.ui.input(c == Cmd::Go);
                if !s.is_empty() {
                    self.navigate(&s)
                }
            }
            Cmd::Home => {
                self.seq += 1;
                self.tabs[self.at] = Tab::blank(self.seq);
                self.show_current()
            }
            Cmd::Sleep => {
                self.auto_sleep = !self.auto_sleep;
                if self.auto_sleep {
                    self.sleep(false)
                } else {
                    for t in &mut self.tabs {
                        t.wake()
                    }
                }
                self.refresh()
            }
            Cmd::Escape => {
                self.ui.set_url(&self.cur().url);
                self.ui.clear_search();
                if let Some(v) = &self.cur().view {
                    if self.cur().loading {
                        let _ = v.core.Stop();
                    }
                    v.focus()
                }
            }
            Cmd::Back | Cmd::Forward | Cmd::Reload => {
                if self.cur().failed {
                    self.navigate(&self.cur().url.clone())
                } else if let Some(v) = &self.cur().view {
                    let _ = match c {
                        Cmd::Back => v.core.GoBack(),
                        Cmd::Forward => v.core.GoForward(),
                        _ if self.cur().loading => v.core.Stop(),
                        _ => v.core.Reload(),
                    };
                }
            }
        }
    }
    unsafe fn info(&mut self, i: usize) {
        let t = &mut self.tabs[i];
        if let Some((url, title)) = t.view.as_ref().and_then(|v| v.info()) {
            t.title = title;
            if i == self.at && GetFocus() != self.ui.address {
                self.ui.set_url(&url);
            }
            t.url = url;
        }
        self.refresh()
    }
    unsafe fn event(&mut self, e: Event) {
        match e {
            Event::Environment(opt) => {
                self.env = opt;
                self.broken = self.env.is_none();
                if self.broken {
                    send(Event::Notice(
                        "Cannot initialize WebView2. Install or repair the Edge WebView2 Runtime.",
                    ));
                } else {
                    for i in 0..self.tabs.len() {
                        if self.at == i || !self.tabs[i].url.is_empty() {
                            self.prepare(i)
                        }
                    }
                }
            }
            Event::Ready(id, opt) => {
                let Some(i) = self.index(id) else {
                    if let Some(c) = opt {
                        let _ = c.Close();
                    }
                    return;
                };
                let t = &mut self.tabs[i];
                t.creating = false;
                let Some(c) = opt else {
                    send(Event::Failed(id));
                    return;
                };
                let Ok(v) = View::init(c.clone(), id) else {
                    let _ = c.Close();
                    send(Event::Failed(id));
                    return;
                };
                if !t.url.is_empty() && !v.navigate(&t.url) {
                    send(Event::Failed(id));
                    return;
                }
                t.view = Some(v);
                if i == self.at {
                    self.layout();
                    if !self.cur().url.is_empty() && GetFocus() == self.ui.h {
                        self.cur().view.as_ref().unwrap().focus()
                    }
                }
            }
            Event::Failed(id) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.view = None;
                    t.failed = true;
                    t.creating = false;
                    t.loading = false;
                    t.pending = false;
                    t.asleep = false;
                    self.refresh()
                }
            }
            Event::Start(id, n) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.loading = true;
                    t.nav = Some(n);
                    self.refresh()
                }
            }
            Event::End(id, n) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    if t.nav == Some(n) {
                        t.loading = false;
                        if self.at != i {
                            if let Some(v) = &t.view {
                                v.memory_hint(true);
                            }
                        }
                        self.info(i)
                    }
                }
            }
            Event::Info(id) => {
                if let Some(i) = self.index(id) {
                    self.info(i)
                }
            }
            Event::Popup(id, url) => {
                if self.cur().id == id {
                    self.add();
                    self.navigate(&url)
                }
            }
            Event::Slept(id, ok) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.pending = false;
                    t.asleep = ok && t.view.as_ref().is_some_and(|v| v.asleep());
                    if i == self.at || !self.auto_sleep {
                        t.wake()
                    }
                    self.refresh()
                }
            }
            Event::Command(c) => self.command(c),
            Event::RestoreAddress => {
                if GetFocus() != self.ui.address {
                    self.ui.set_url(&self.cur().url)
                }
            }
            Event::Layout => self.layout(),
            Event::Move => {
                if let Some(v) = &self.cur().view {
                    let _ = v.controller.NotifyParentWindowPositionChanged();
                }
            }
            Event::Tick => {
                if self.auto_sleep {
                    self.sleep(false)
                }
                let t = &mut self.tabs[self.at];
                if t.url.is_empty()
                    && t.view.is_some()
                    && t.last.elapsed() > Duration::from_secs(45)
                {
                    t.view = None;
                }
            }
            Event::Notice(s) => {
                if cfg!(feature = "bench") {
                    self.exit = true
                } else {
                    MessageBoxW(
                        self.ui.h,
                        wide(s).as_ptr(),
                        w!("Vesper Rust"),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            Event::Exit => self.exit = true,
        }
    }
    unsafe fn drain(&mut self) {
        while !self.exit {
            let Some(e) = EVENTS.with(|q| q.borrow_mut().pop_front()) else {
                break;
            };
            self.event(e);
        }
    }
    unsafe fn dispatch(&mut self, msg: &MSG) {
        if msg.message == WM_QUIT {
            self.exit = true;
            return;
        }
        if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
            if let Some(c) = shortcut(msg.wParam as u32) {
                self.command(c);
                return;
            }
            if msg.hwnd == self.ui.address || msg.hwnd == self.ui.search {
                match msg.wParam {
                    13 => {
                        self.command(Cmd::Submit);
                        return;
                    }
                    27 => {
                        self.command(Cmd::Escape);
                        return;
                    }
                    65 if GetKeyState(VK_CONTROL as i32) < 0 => {
                        SendMessageW(msg.hwnd, EM_SETSEL, 0, -1);
                        return;
                    }
                    _ => (),
                }
            }
        }
        TranslateMessage(msg);
        DispatchMessageW(msg);
        self.drain()
    }
}
unsafe fn run() -> i32 {
    let start = Instant::now();
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return 1;
    };
    #[cfg(not(feature = "bench"))]
    let profile = {
        let mutex = windows_sys::Win32::System::Threading::CreateMutexW(
            null(),
            0,
            w!("Local\\VesperRustExperimental01"),
        );
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            let old = FindWindowW(w!("VesperRustWindow"), null());
            if !old.is_null() {
                if IsIconic(old) != 0 {
                    ShowWindow(old, SW_RESTORE);
                }
                SetForegroundWindow(old);
            }
            return 0;
        }
        base.join("VesperRustExperimental")
    };
    #[cfg(feature = "bench")]
    let profile = base.join("VesperBench").join("Rust").join(format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    if std::fs::create_dir_all(&profile).is_err() {
        return 1;
    }
    if web::start(&profile).is_err() {
        send(Event::Environment(None))
    }
    let ui = ui::Window::new();
    WINDOW.with(|h| h.set(ui.h));
    let mut a = App {
        ui,
        tabs: vec![Tab::blank(1)],
        at: 0,
        seq: 1,
        closed: VecDeque::new(),
        env: None,
        broken: false,
        exit: false,
        auto_sleep: true,
    };
    a.layout();
    ShowWindow(
        a.ui.h,
        if cfg!(feature = "bench") {
            SW_SHOWNOACTIVATE
        } else {
            SW_SHOW
        },
    );
    UpdateWindow(a.ui.h);
    a.drain();
    #[cfg(feature = "bench")]
    let status = bench::run(&mut a, start);
    #[cfg(not(feature = "bench"))]
    let status = {
        let _ = start;
        a.ui.focus_address(false);
        let mut m = MSG::default();
        while !a.exit && GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            a.dispatch(&m);
            a.drain();
        }
        0
    };
    a.tabs.clear();
    a.env = None;
    WINDOW.with(|h| h.set(null_mut()));
    DestroyWindow(a.ui.h);
    status
}
fn main() {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return;
        }
        let status = run();
        CoUninitialize();
        std::process::exit(status)
    }
}
