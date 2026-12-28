#![windows_subsystem = "windows"]
mod actions;
#[cfg(feature = "bench")]
mod bench;
mod native;
mod profile;
mod security;
mod shell;
mod saver;
#[cfg(test)]
mod tests;
mod web;
use native::{wide, Window};
use profile::{Link, Profile, Writer};
use serde_json::{json, Value};
use shell::Shell;
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use web::{Popup, View};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

enum Event {
    Probed(saver::Probe),
    NonGet(u64),
    Environment(Option<ICoreWebView2Environment>),
    Ready(u64, Option<ICoreWebView2Controller>),
    Ui(Value),
    Layout,
    Moved,
    Timer(usize),
    Exit,
    CloseRequest,
    TrayOpen,
    Command(&'static str),
    Notice(&'static str),
    Start(u64, u64),
    End(u64, u64, bool),
    Info(u64),
    Media(u64),
    Committed(u64, u64),
    Failed(u64),
    Close(u64),
    Download(u64, ICoreWebView2DownloadOperation),
    DownloadUpdate,
    Full(u64, bool),
    Icon(u64),
    IconData(u64, u64, String),
    Preview(u64, String),
    Popup(u64, String, Popup),
    Slept(u64, bool),
}
thread_local! {
 static WINDOW:std::cell::Cell<HWND>=const {std::cell::Cell::new(null_mut())};
 static EVENTS:RefCell<VecDeque<Event>>=const {RefCell::new(VecDeque::new())};
}
// Avoid mutable app borrows inside reentrant WebView2 callbacks.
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
        })
    }
}
struct Tab {
    saver:saver::State,
    id: u64,
    url: String,
    title: String,
    icon: String,
    view: Option<View>,
    creating: bool,
    loading: bool,
    nav: u64,
    last: Instant,
    asleep: bool,
    pending: bool,
    failed: bool,
    capture: bool,
    audio: bool,
    muted: bool,
    popup: Option<Popup>,
    opener: Option<u64>,
}
impl Tab {
    fn new(id: u64, l: Link) -> Self {
        Self {
            id,
            saver:saver::State{pinned:l.pinned,..Default::default()},url: l.url,
            title: l.title,
            icon: String::new(),
            view: None,
            creating: false,
            loading: false,
            nav: 0,
            last: Instant::now(),
            asleep: false,
            pending: false,
            failed: false,
            capture: false,
            audio: false,
            muted: false,
            popup: None,
            opener: None,
        }
    }
    fn blank(id: u64) -> Self {
        Self::new(id, Link::default())
    }
    unsafe fn wake(&mut self, native: bool) {
        if let Some(v) = &self.view {
            if self.asleep || self.pending {
                if native {
                    v.resume()
                } else {
                    v.lifecycle(self.id, false);
                }
            }
            if !self.url.is_empty() {
                v.memory_hint(false)
            }
        }
        self.asleep = false;
        self.last = Instant::now();
    }
}
struct App {
    ui: Window,
    shell: Option<Shell>,
    online: bool,
    env: Option<ICoreWebView2Environment>,
    tabs: Vec<Tab>,
    at: usize,
    seq: u64,
    closed: VecDeque<Link>,
    downloads: VecDeque<ICoreWebView2DownloadOperation>,
    p: Profile,
    root: PathBuf,
    writer: Option<Writer>,
    exit: bool,
    broken: bool,
    panel: String,
    ticket: u64,
    capturing: bool,
    native_sleep: bool,
    no_low: bool,
    dirty: bool,
}
impl App {
    fn cur(&self) -> &Tab {
        &self.tabs[self.at]
    }
    fn index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }
    unsafe fn post(&self, v: Value) {
        if self.online {
            if let Some(s) = &self.shell {
                s.post(v)
            }
        }
    }
    unsafe fn layout(&self) {
        let t = self.cur();
        let show =
            !t.url.is_empty() && t.view.is_some() && (self.panel.is_empty() || self.capturing);
        self.ui.layout(self.shell.as_ref(), t.view.as_ref(), show, self.p.prefs.topbar);
    }
    unsafe fn refresh(&self) {
        if !self.online || self.exit {
            return;
        }
        let t = self.cur();
        let (back, fwd, _, _) = t.view.as_ref().map(|v| v.state()).unwrap_or_default();
        let tabs:Vec<_>=self.tabs.iter().map(|t|json!({"id":t.id,"title":if t.url.is_empty(){"New tab"}else if t.title.is_empty(){&t.url}else{&t.title},"discarded":t.saver.discarded,"pinned":t.saver.pinned,"loaded":t.view.is_some(),"loading":t.loading,"asleep":t.asleep,"failed":t.failed,"audio":t.audio,"mute":t.muted})).collect();
        self.post(json!({"kind":"state","tabs":tabs,"id":t.id,"url":t.url,"back":back,"forward":fwd,"saved":self.p.favorites.iter().any(|l|l.url==t.url),"max":IsZoomed(self.ui.h)!=0,"full":self.ui.full,"min":IsIconic(self.ui.h)!=0||IsWindowVisible(self.ui.h)==0,"prefs":self.p.prefs,"shortcuts":self.p.shortcuts}));
    }
    unsafe fn changed(&mut self) {
        self.dirty = true;
        SetTimer(self.ui.h, 2, 600, None);
    }
    fn save(&mut self) {
        self.p.tabs = if self.p.prefs.restore {
            self.tabs
                .iter()
                .map(|t|Link{pinned:t.saver.pinned,..Link::new(&t.title,&t.url)})
                .collect()
        } else {
            Vec::new()
        };
        self.p.selected = if self.p.prefs.restore { self.at } else { 0 };
        if let Some(w) = &self.writer {
            w.save(&self.p)
        }
        self.dirty = false;
    }
    unsafe fn prepare(&mut self, i: usize) {
        let Some(env) = &self.env else { return };
        let t = &mut self.tabs[i];
        if t.view.is_some() || t.creating || t.failed {
            return;
        }
        if t.url.is_empty() && (i != self.at || !self.p.prefs.preload || IsIconic(self.ui.h) != 0) {
            return;
        }
        t.creating = true;
        if web::create(env, self.ui.host, t.id).is_err() {
            send(Event::Failed(t.id))
        }
    }
    unsafe fn deactivate(&mut self) {
        self.ui.fullscreen(false);
        let t = &mut self.tabs[self.at];
        t.last = Instant::now();
        if let Some(v) = &t.view {
            let _ = v.controller.SetIsVisible(false);
            if !self.no_low && !t.loading && !t.capture && !t.url.is_empty() {
                v.memory_hint(true)
            }
        }
        if t.url.is_empty() {
            t.view = None;
        }
    }
    unsafe fn show(&mut self) {
        self.dismiss();
        self.tabs[self.at].saver.discarded=false;
        security::set_active_tab(self.tabs[self.at].id);
        self.tabs[self.at].wake(self.native_sleep);
        if !self.cur().url.is_empty() && !self.cur().failed && self.cur().view.is_none() {
            self.tabs[self.at].loading = true
        }
        self.prepare(self.at);
        self.layout();
        self.refresh();
        self.changed();
        if self.cur().url.is_empty() {
            self.focus("query")
        } else if !cfg!(feature = "bench") {
            if let Some(v) = &self.cur().view {
                v.focus()
            }
        }
    }
    unsafe fn select(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        if i != self.at {
            self.deactivate();
            self.at = i;
            self.show()
        } else {
            self.dismiss()
        }
    }
    unsafe fn add(&mut self, l: Link) {
        if self.tabs.len() >= 80 {
            send(Event::Notice("The 80-tab limit has been reached."));
            return;
        }
        self.deactivate();
        self.seq += 1;
        self.at = self.tabs.len();
        self.tabs.push(Tab::new(self.seq, l));
        self.show();
    }
    unsafe fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let active = i == self.at;
        if active {
            self.ui.fullscreen(false)
        }
        let t = self.tabs.remove(i);
        if !t.url.is_empty() {
            self.closed.push_front(Link::new(&t.title, &t.url));
            self.closed.truncate(50);
        }
        let parent = t.opener.and_then(|id| self.index(id));
        drop(t);
        if self.tabs.is_empty() {
            self.seq += 1;
            self.tabs.push(Tab::blank(self.seq))
        }
        if active {
            self.at = parent.unwrap_or(i.min(self.tabs.len() - 1));
            self.show()
        } else {
            if i < self.at {
                self.at -= 1
            }
            self.refresh();
            self.changed()
        }
    }
    unsafe fn navigate(&mut self, input: &str) {
        let Some(url) = web::resolve(input, self.p.prefs.engine, true) else {
            send(Event::Notice(
                "Enter an HTTP or HTTPS address or a search term.",
            ));
            return;
        };
        self.dismiss();
        let t = &mut self.tabs[self.at];
        t.url = url;
        t.saver.scroll=None;
        t.title.clear();
        t.loading = true;
        t.failed = false;
        t.last = Instant::now();
        if let Some(v) = &t.view {
            if !v.navigate(&t.url) {
                send(Event::Failed(t.id))
            }
        }
        self.prepare(self.at);
        self.layout();
        self.refresh();
        self.changed();
        if !cfg!(feature = "bench") {
            if let Some(v) = &self.cur().view {
                v.focus()
            }
        }
    }
    unsafe fn ready(&mut self, id: u64, c: Option<ICoreWebView2Controller>) {
        if id == 0 {
            if let Some(s) = c.and_then(|c| Shell::init(c, &self.root).ok()) {
                self.shell = Some(s);
                self.layout();
            } else {
                self.fatal()
            }
            return;
        }
        let Some(i) = self.index(id) else {
            if let Some(c) = c {
                let _ = c.Close();
            }
            return;
        };
        let t = &mut self.tabs[i];
        t.creating = false;
        if t.url.is_empty() && (i != self.at || !self.p.prefs.preload) {
            if let Some(c) = c {
                let _ = c.Close();
            }
            return;
        }
        let Some(c) = c else {
            send(Event::Failed(id));
            return;
        };
        let Ok(v) = View::init(c.clone(), id) else {
            let _ = c.Close();
            send(Event::Failed(id));
            return;
        };
        v.color(self.p.prefs.theme);
        if t.muted{v.toggle_mute()}
        if let Some(p) = t.popup.take() {
            if p.args.SetNewWindow(&v.core).is_err() {
                send(Event::Failed(id));
                return;
            }
            drop(p);
        } else if !t.url.is_empty() && !v.navigate(&t.url) {
            send(Event::Failed(id));
            return;
        }
        t.view = Some(v);
        if self.at == i {
            self.layout();
            if !cfg!(feature = "bench") && !self.cur().url.is_empty() && self.panel.is_empty() {
                self.cur().view.as_ref().unwrap().focus();
            }
        }
        self.refresh();
    }
    unsafe fn info(&mut self, i: usize, visit: bool) {
        let t = &mut self.tabs[i];
        if let Some(v) = &t.view {
            let (_, _, audio, muted) = v.state();
            t.audio = audio;
            t.muted = muted;
            if audio && (t.pending || t.asleep) {
                t.wake(self.native_sleep);
            }
            if let Some((url, title)) = t.view.as_ref().and_then(|w| w.info()) {
                if !t.loading || visit || t.url == url {
                    t.url = url;
                    t.title = title.chars().take(256).collect();
                    if visit && !self.p.prefs.memory_history {
                        self.p.history.retain(|l| l.url != t.url);
                        self.p.history.insert(0, Link::new(&t.title, &t.url));
                        self.p.history.truncate(300);
                    }
                    self.changed();
                }
            }
        }
        self.refresh()
    }
    unsafe fn sleep(&mut self) {
        match self.p.prefs.saver {
            saver::Mode::Off=>return,
            saver::Mode::Freeze=>(),
            _=>return self.reduce(),
        }
        let mins = self.p.prefs.sleep;
        if mins == 0 {
            return;
        }
        for (i, t) in self.tabs.iter_mut().enumerate() {
            if i == self.at
                || t.url.is_empty()
                || t.pending
                || t.asleep
                || t.loading
                || t.failed
                || t.capture
                || t.saver.pinned || t.saver.downloading() || saver::matches_site(&t.url,&self.p.prefs.exceptions)
                || t.last.elapsed() < Duration::from_secs(mins as u64 * 60)
            {
                continue;
            }
            if let Some(v) = &t.view {
                if !v.active() {
                    t.pending = if self.native_sleep {
                        v.sleep(t.id)
                    } else {
                        v.lifecycle(t.id, true)
                    };
                }
            }
        }
    }
    unsafe fn close_or_tray(&mut self) {
        if !cfg!(feature = "bench") && self.p.prefs.tray && !self.broken {
            self.dismiss();
            self.save();
            self.ui.tray_add();
            ShowWindow(self.ui.h, SW_HIDE);
            self.layout();
            self.refresh();
        } else {
            self.ui.tray_remove();
            self.exit = true;
        }
    }
    unsafe fn restore_from_tray(&mut self) {
        if self.p.prefs.hello_lock && !security::verify_windows_hello(null_mut()) {
            return;
        }
        self.ui.tray_remove();
        ShowWindow(self.ui.h, SW_SHOW);
        if IsIconic(self.ui.h) != 0 {
            ShowWindow(self.ui.h, SW_RESTORE);
        }
        SetForegroundWindow(self.ui.h);
        self.layout();
        self.refresh();
    }
    fn fatal(&mut self) {
        self.broken = true;
        send(Event::Notice(
            "Vesper could not start. Check the Microsoft Edge WebView2 Runtime.",
        ));
        send(Event::Exit);
    }
    unsafe fn event(&mut self, e: Event) {
        match e {
            Event::Probed(p)=>self.finish_probe(p),
            Event::NonGet(id)=>if let Some(i)=self.index(id){self.tabs[i].saver.unsafe_request=true;},
            Event::Ui(v) => self.message(v),
            Event::Command(k) => self.command(k),
            Event::Notice(s) => {
                if cfg!(feature = "bench") {
                    self.broken = true
                } else {
                    MessageBoxW(
                        self.ui.h,
                        wide(s).as_ptr(),
                        w!("Vesper Rust"),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            Event::Exit => {
                self.ui.tray_remove();
                self.exit = true;
            }
            Event::CloseRequest => self.close_or_tray(),
            Event::TrayOpen => self.restore_from_tray(),
            Event::Layout => {
                self.layout();
                self.refresh()
            }
            Event::Moved => {
                if let Some(s) = &self.shell {
                    let _ = s.c.NotifyParentWindowPositionChanged();
                }
                if let Some(v) = &self.cur().view {
                    let _ = v.controller.NotifyParentWindowPositionChanged();
                }
            }
            Event::Timer(1) => {
                self.sleep();
                let t = &mut self.tabs[self.at];
                if t.url.is_empty() && t.last.elapsed() >= Duration::from_secs(45) {
                    t.view = None;
                }
            }
            Event::Timer(2) => {
                KillTimer(self.ui.h, 2);
                if self.dirty {
                    self.save()
                }
            }
            Event::Timer(3) => {
                KillTimer(self.ui.h, 3);
                if self.capturing {
                    self.preview(self.ticket, String::new());
                }
            }
            Event::Timer(4) => {
                KillTimer(self.ui.h, 4);
                if !self.online {
                    send(Event::Notice(
                        "The Vesper interface did not load. Close Vesper Rust and start it again.",
                    ));
                    send(Event::Exit);
                }
            }
            Event::Timer(_) => (),
            Event::Environment(Some(env)) => {
                if web::create(&env, self.ui.h, 0).is_err() {
                    self.fatal();
                    return;
                }
                self.env = Some(env);
                self.prepare(self.at);
            }
            Event::Environment(None) => self.fatal(),
            Event::Ready(id, c) => self.ready(id, c),
            Event::Failed(id) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.view = None;
                    t.popup = None;
                    t.creating = false;
                    t.loading = false;
                    t.failed = true;
                    t.asleep = false;
                    t.pending = false;
                    self.layout();
                    self.refresh()
                }
            }
            Event::Start(id, n) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.loading = true;
                    t.nav = n;
                    t.saver.committed=false; t.saver.probing=None; t.saver.unsafe_request=false;
                    self.refresh()
                }
            }
            Event::Committed(id, n) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    if t.nav == n {
                        t.capture = false;
                        t.icon.clear();
                        self.post(json!({"kind":"icon","id":id,"icon":""}));
                    }
                }
            }
            Event::End(id, n, ok) => {
                if let Some(i) = self.index(id) {
                    if self.tabs[i].nav == n {
                        self.tabs[i].loading = false;
                        self.tabs[i].saver.committed=ok;
                        self.info(i, ok);
                        if ok{self.restore_scroll(i);}
                        let t = &self.tabs[i];
                        if i != self.at && !t.capture && !self.no_low {
                            if let Some(v) = &t.view {
                                v.memory_hint(true)
                            }
                        }
                    }
                }
            }
            Event::Info(id) => {
                if let Some(i) = self.index(id) {
                    self.info(i, false)
                }
            }
            Event::Media(id) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.capture = true;
                    t.wake(self.native_sleep)
                }
            }
            Event::Close(id) => {
                if let Some(i) = self.index(id) {
                    self.close(i)
                }
            }
            Event::Full(id, on) => {
                if self.cur().id == id {
                    self.dismiss();
                    self.ui.fullscreen(on);
                    self.layout();
                    self.refresh()
                }
            }
            Event::Icon(id) => {
                if let Some(i) = self.index(id) {
                    let t = &self.tabs[i];
                    if let Some(v) = &t.view {
                        let _ = v.icon(id, t.nav);
                    }
                }
            }
            Event::IconData(id, nav, data) => {
                if let Some(i) = self.index(id) {
                    if self.tabs[i].nav == nav {
                        self.tabs[i].icon = data;
                        self.post(json!({"kind":"icon","id":id,"icon":self.tabs[i].icon}));
                    }
                }
            }
            Event::Download(id,op) => {
                if let Some(i)=self.index(id){self.tabs[i].saver.transfers.push(op.clone());}
                self.downloads.push_front(op);
                self.downloads.truncate(20);
                self.update_downloads()
            }
            Event::DownloadUpdate => {
                for t in &mut self.tabs { t.saver.transfers.retain(|op|{
                    let mut s=COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                    op.State(&mut s).is_err()||s==COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS
                });}
                self.update_downloads()
            },
            Event::Preview(n, image) => self.preview(n, image),
            Event::Popup(id, url, popup) => {
                if self.index(id).is_some() && self.tabs.len() < 80 {
                    self.seq += 1;
                    let mut t = Tab::new(self.seq, Link::new("", &url));
                    t.popup = Some(popup);
                    t.opener = Some(id);
                    t.loading = true;
                    let activate = self.cur().id == id && self.panel.is_empty();
                    let i = self.tabs.len();
                    self.tabs.push(t);
                    if activate {
                        self.select(i)
                    } else {
                        self.prepare(i);
                        self.refresh()
                    }
                }
            }
            Event::Slept(id, ok) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.pending = false;
                    t.asleep = ok
                        && t.view
                            .as_ref()
                            .is_some_and(|v| !self.native_sleep || v.asleep());
                    if i == self.at || self.p.prefs.saver!=saver::Mode::Freeze || t.saver.pinned || self.p.prefs.sleep == 0 || t.capture || t.audio || t.loading
                    {
                        t.wake(self.native_sleep)
                    } else if t.asleep && !self.native_sleep && !self.no_low {
                        if let Some(v) = &t.view {
                            v.memory_hint(true)
                        }
                    }
                    self.refresh();
                }
            }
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
    unsafe fn dispatch(&mut self, m: &MSG) {
        if m.message == WM_QUIT {
            self.exit = true;
            return;
        }
        TranslateMessage(m);
        DispatchMessageW(m);
        self.drain()
    }
}
unsafe fn run() -> i32 {
    let now = Instant::now();
    windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
        windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    );
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return 1;
    };
    #[cfg(not(feature = "bench"))]
    let root = {
        let mutex = windows_sys::Win32::System::Threading::CreateMutexW(
            null(),
            0,
            w!("Local\\VesperRust042"),
        );
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            let h = FindWindowW(w!("VesperRust042Window"), null());
            if !h.is_null() {
                PostMessageW(h, WM_APP + 11, 0, 0);
                ShowWindow(h, SW_SHOW);
                if IsIconic(h) != 0 {
                    ShowWindow(h, SW_RESTORE);
                }
                SetForegroundWindow(h);
            }
            return 0;
        }
        base.join("VesperRust042")
    };
    #[cfg(feature = "bench")]
    let root = base.join("VesperBench").join("Rust042").join(format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    if std::fs::create_dir_all(root.join("images")).is_err() {
        return 1;
    }
    let Ok(p) = Profile::load(&root) else {
        MessageBoxW(
            null_mut(),
            w!("Cannot read the profile."),
            w!("Vesper Rust"),
            MB_OK,
        );
        return 1;
    };
    security::sync_flags(&p.prefs);
    if !cfg!(feature = "bench") && p.prefs.hello_lock && !security::verify_windows_hello(null_mut()) {
        return 0;
    }
    if web::start(&root.join("WebView")).is_err() {
        send(Event::Environment(None))
    }
    let ui = Window::new();
    WINDOW.with(|h| h.set(ui.h));
    let writer = Some(Writer::new(root.clone(), ui.h));
    let mut tabs: Vec<_> = p
        .tabs
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, l)| Tab::new(i as u64 + 1, l))
        .collect();
    if tabs.is_empty() {
        tabs.push(Tab::blank(1))
    }
    let at = p.selected.min(tabs.len() - 1);
    tabs[at].loading = !tabs[at].url.is_empty();
    security::set_active_tab(tabs[at].id);
    let trial = if cfg!(feature = "bench") {
        std::env::var("VESPER_TRIAL").unwrap_or_default()
    } else {
        String::new()
    };
    let mut a = App {
        ui,
        shell: None,
        online: false,
        env: None,
        seq: tabs.len() as u64,
        tabs,
        at,
        p,
        root,
        writer,
        closed: VecDeque::new(),
        downloads: VecDeque::new(),
        exit: false,
        broken: false,
        panel: String::new(),
        ticket: 0,
        capturing: false,
        native_sleep: trial == "suspend" || trial == "normal",
        no_low: trial == "normal",
        dirty: false,
    };
    if matches!(trial.as_str(),"smoke"|"normal"|"suspend"|"freeze"|"load50"){a.p.prefs.saver=saver::Mode::Freeze;}
    ShowWindow(
        a.ui.h,
        if cfg!(feature = "bench") {
            SW_SHOWNOACTIVATE
        } else {
            SW_SHOW
        },
    );
    SetTimer(a.ui.h, 4, 20000, None);
    a.drain();
    #[cfg(feature = "bench")]
    let status = bench::run(&mut a, now);
    #[cfg(not(feature = "bench"))]
    let status = {
        let _ = now;
        let mut m = MSG::default();
        while !a.exit && GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            a.dispatch(&m)
        }
        0
    };
    if a.dirty {
        a.save()
    }
    a.tabs.clear();
    a.shell = None;
    a.downloads.clear();
    a.env = None;
    if !a.writer.take().unwrap().finish() {
        MessageBoxW(a.ui.h, w!("Profile save failed."), w!("Vesper Rust"), MB_OK);
    }
    a.ui.tray_remove();
    WINDOW.with(|h| h.set(null_mut()));
    DestroyWindow(a.ui.h);
    status
}
fn main() {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return;
        }
        let result = run();
        CoUninitialize();
        std::process::exit(result)
    }
}
