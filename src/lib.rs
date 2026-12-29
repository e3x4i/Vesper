mod cef;
mod native;
mod profile;
mod saver;
mod security;
#[cfg(test)]
mod tests;

use native::Window;
use profile::{Link, Profile, Writer};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::VecDeque,
    env,
    ffi::CStr,
    fs,
    os::raw::{c_char, c_int, c_void},
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicIsize, Ordering},
        Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        System::Threading::CreateMutexW,
        UI::{
            HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            Input::KeyboardAndMouse::ReleaseCapture,
            WindowsAndMessaging::*,
        },
    },
};

const SHELL_URL: &str = "https://vesper.internal/index.html";

pub enum Event {
    Layout,
    Timer(usize),
    CloseRequest,
    TrayOpen,
    Quit,
    Notice(String),
    Command(&'static str),
    Cef(u64, c_int, String),
}

static QUEUE: OnceLock<Mutex<VecDeque<Event>>> = OnceLock::new();
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn queue() -> &'static Mutex<VecDeque<Event>> {
    QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn send(e: Event) {
    if let Ok(mut q) = queue().lock() {
        q.push_back(e);
    }
    let h = MAIN_HWND.load(Ordering::Acquire) as HWND;
    if !h.is_null() {
        unsafe {
            PostMessageW(h, WM_APP + 1, 0, 0);
        }
    }
}

pub unsafe fn drain_events() {
    loop {
        let next = queue().lock().ok().and_then(|mut q| q.pop_front());
        let Some(ev) = next else { break };
        APP.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                if let Some(app) = b.as_mut() {
                    app.handle(ev);
                }
            }
        });
    }
}

extern "C" fn on_cef_event(tab_id: u64, kind: c_int, text: *const c_char) {
    let s = if text.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(text).to_string_lossy().into_owned() }
    };
    send(Event::Cef(tab_id, kind, s));
}

extern "C" fn on_cef_policy(tab_id: u64, kind: c_int, text: *const c_char) -> c_int {
    let s = if text.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(text).to_str().unwrap_or("") }
    };
    match kind {
        // 1 = main-frame browse
        1 => {
            if !cef::is_site(s) {
                return 1;
            }
            if security::https_only() && security::upgrade_https(s).is_some() {
                return 2;
            }
            0
        }
        // 2 = subresource (AdBlock / Trackers)
        2 => {
            if security::should_block_subresource(s) {
                1
            } else {
                0
            }
        }
        // 3 = download
        3 => {
            if security::safe_downloads() {
                if tab_id != security::active_tab() {
                    send(Event::Notice(
                        "Background download blocked by Vesper security.".into(),
                    ));
                    return 1;
                }
                if security::is_risky_download(s) {
                    send(Event::Notice(
                        "Risky executable download blocked. You can change this in Settings → Privacy & Security.".into(),
                    ));
                    return 1;
                }
            }
            0
        }
        // 4 = permission
        4 => match s {
            "cam" if security::block_camera() => 1,
            "mic" if security::block_mic() => 1,
            "geo" if security::block_geo() => 1,
            "notify" if security::block_notify() => 1,
            _ => 0,
        },
        // 5 = send DNT / Sec-GPC headers (Balanced / Strict)
        5 => {
            if security::tracking_level() >= 1 {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

// CEF EVENTFLAG_SHIFT_DOWN = 1<<1, CONTROL_DOWN = 1<<2, ALT_DOWN = 1<<3
extern "C" fn on_cef_key(_tab_id: u64, vk: c_int, modifiers: u32) -> c_int {
    let shift = (modifiers & (1 << 1)) != 0;
    let ctrl = (modifiers & (1 << 2)) != 0;
    let alt = (modifiers & (1 << 3)) != 0;
    let cmd: Option<&'static str> = if ctrl && !alt {
        match vk {
            84 if shift => Some("reopen"),
            84 => Some("add"),
            87 | 115 => Some("close"),
            69 | 75 | 76 => Some("address"),
            188 => Some("settings"),
            82 if shift => Some("hard"),
            116 => Some("hard"),
            82 => Some("reload"),
            72 => Some("history"),
            68 => Some("bookmark"),
            74 => Some("downloads"),
            79 if shift => Some("favorites"),
            9 if shift => Some("prev"),
            9 | 34 => Some("next"),
            33 => Some("prev"),
            187 | 107 => Some("in"),
            189 | 109 => Some("out"),
            48 | 96 => Some("reset"),
            49..=57 => Some(["1", "2", "3", "4", "5", "6", "7", "8", "9"][(vk - 49) as usize]),
            _ => None,
        }
    } else if alt && !ctrl {
        match vk {
            37 => Some("back"),
            39 => Some("forward"),
            36 => Some("home"),
            68 => Some("address"),
            115 => Some("exit"),
            _ => None,
        }
    } else {
        match vk {
            116 => Some("reload"),
            117 => Some("address"),
            122 => Some("full"),
            27 => Some("escape"),
            _ => None,
        }
    };
    if let Some(c) = cmd {
        send(Event::Command(c));
        1
    } else {
        0
    }
}

struct Tab {
    id: u64,
    url: String,
    title: String,
    icon: String,
    live: bool,
    created: bool,
    loading: bool,
    can_back: bool,
    can_fwd: bool,
    muted: bool,
    pinned: bool,
    discarded: bool,
    unsafe_request: bool,
    media: bool,
    scroll: Option<(String, [i32; 2])>,
    probe_nonce: Option<u64>,
    probing: Option<Instant>,
    last: Instant,
}

impl Tab {
    fn new(id: u64, l: Link) -> Self {
        Self {
            id,
            url: l.url,
            title: l.title,
            icon: String::new(),
            live: false,
            created: false,
            loading: false,
            can_back: false,
            can_fwd: false,
            muted: false,
            pinned: l.pinned,
            discarded: false,
            unsafe_request: false,
            media: false,
            scroll: None,
            probe_nonce: None,
            probing: None,
            last: Instant::now(),
        }
    }
    fn blank(id: u64) -> Self {
        Self::new(id, Link::default())
    }
}

struct App {
    ui: Window,
    root: PathBuf,
    p: Profile,
    vault: Vec<profile::VaultEntry>,
    vault_unlocked: bool,
    writer: Option<Writer>,
    tabs: Vec<Tab>,
    closed: VecDeque<Link>,
    downloads: VecDeque<(String, String)>,
    at: usize,
    seq: u64,
    panel: String,
    shell_ready: bool,
    dirty: bool,
    closing: bool,
}

impl App {
    fn cur(&self) -> &Tab {
        &self.tabs[self.at]
    }
    fn index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    unsafe fn post(&self, v: Value) {
        if !self.shell_ready || self.closing {
            return;
        }
        let js = format!("window.__vesperRecv&&window.__vesperRecv({});", v);
        let c = cef::cstr(&js);
        cef::vesper_cef_exec_js(0, c.as_ptr());
    }

    unsafe fn top_h(&self) -> i32 {
        if self.ui.full {
            0
        } else {
            let d = native::dpi(self.ui.h);
            (80 * d + 48) / 96
        }
    }

    unsafe fn layout(&self) {
        let mut r = RECT::default();
        GetClientRect(self.ui.h, &mut r);
        let active = IsWindowVisible(self.ui.h) != 0 && IsIconic(self.ui.h) == 0;
        let w = r.right.max(1);
        let h = r.bottom.max(1);
        let top = self.top_h();
        let cur = self.cur();
        let show_page = !cur.url.is_empty() && cur.live && self.panel.is_empty();

        // Shell covers full window when showing home or any panel/menu/settings,
        // or just the top bar (80px) when a web page is visible below it.
        let shell_h = if show_page { top } else { h };
        let shell_vis = if active && (!self.ui.full || !show_page) {
            1
        } else {
            0
        };
        cef::vesper_cef_resize(0, 0, 0, w, shell_h.max(1), shell_vis);

        for (i, t) in self.tabs.iter().enumerate() {
            if t.live {
                let vis = if active && show_page && i == self.at {
                    1
                } else {
                    0
                };
                cef::vesper_cef_resize(t.id, 0, top, w, (h - top).max(1), vis);
            }
        }
    }

    unsafe fn refresh(&self) {
        if !self.shell_ready || self.closing {
            return;
        }
        let t = self.cur();
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "title": if t.url.is_empty() { "New tab" } else if t.title.is_empty() { &t.url } else { &t.title },
                    "discarded": t.discarded,
                    "pinned": t.pinned,
                    "loaded": t.live,
                    "loading": t.loading,
                    "asleep": false,
                    "failed": false,
                    "audio": false,
                    "mute": t.muted
                })
            })
            .collect();
        self.post(json!({
            "kind": "state",
            "tabs": tabs,
            "id": t.id,
            "url": t.url,
            "back": t.can_back,
            "forward": t.can_fwd,
            "saved": self.p.favorites.iter().any(|l| l.url == t.url),
            "max": IsZoomed(self.ui.h) != 0,
            "full": self.ui.full,
            "min": IsIconic(self.ui.h) != 0 || IsWindowVisible(self.ui.h) == 0,
            "prefs": self.p.prefs,
            "shortcuts": self.p.shortcuts
        }));
    }

    unsafe fn changed(&mut self) {
        self.dirty = true;
        SetTimer(self.ui.h, 2, 600, None);
    }

    fn save(&mut self) {
        self.p.tabs = if self.p.prefs.restore {
            self.tabs
                .iter()
                .map(|t| Link {
                    pinned: t.pinned,
                    ..Link::new(&t.title, &t.url)
                })
                .collect()
        } else {
            Vec::new()
        };
        self.p.selected = if self.p.prefs.restore { self.at } else { 0 };
        if let Some(w) = &self.writer {
            w.save(&self.p);
        }
        self.dirty = false;
    }

    unsafe fn ensure_live(&mut self, i: usize) {
        if self.tabs[i].live || self.tabs[i].url.is_empty() {
            return;
        }
        let mut r = RECT::default();
        GetClientRect(self.ui.h, &mut r);
        let top = self.top_h();
        let w = r.right.max(1);
        let h = (r.bottom - top).max(1);
        let t = &mut self.tabs[i];
        let u = cef::cstr(&t.url);
        let ok = cef::vesper_cef_create_tab(
            t.id,
            0,
            self.ui.h as *mut c_void,
            0,
            top,
            w,
            h,
            u.as_ptr(),
        ) != 0;
        t.live = ok;
        t.loading = ok;
        t.discarded = false;
    }

    unsafe fn send_vault(&self, denied: bool) {
        let items: Vec<&profile::VaultEntry> = if self.vault_unlocked {
            self.vault.iter().collect()
        } else {
            Vec::new()
        };
        self.post(json!({
            "kind": "vault",
            "unlocked": self.vault_unlocked,
            "denied": denied,
            "count": self.vault.len(),
            "items": items
        }));
    }

    unsafe fn dismiss(&mut self) {
        self.vault_unlocked = false;
        if !self.panel.is_empty() {
            self.panel.clear();
            self.post(json!({"kind": "dismiss"}));
            self.layout();
        }
    }

    unsafe fn open_panel(&mut self, name: &str) {
        if self.panel == name {
            self.dismiss();
            return;
        }
        if self.ui.full {
            self.ui.fullscreen(false);
        }
        self.panel = name.into();
        self.layout();
        match name {
            "history" | "favorites" => {
                self.post(json!({
                    "kind": "library",
                    "name": name,
                    "history": self.p.history,
                    "favorites": self.p.favorites,
                    "closed": !self.closed.is_empty()
                }));
            }
            "notes" => {
                self.post(json!({"kind": "panel", "name": "notes", "notes": self.p.notes}));
            }
            "downloads" => {
                self.post(json!({"kind": "panel", "name": "downloads"}));
                self.push_downloads();
            }
            _ => {
                self.post(json!({"kind": "panel", "name": name}));
            }
        }
    }

    unsafe fn push_downloads(&self) {
        if self.panel != "downloads" {
            return;
        }
        let items: Vec<_> = self
            .downloads
            .iter()
            .map(|(n, st)| json!([n, st]))
            .collect();
        self.post(json!({"kind": "downloads", "items": items}));
    }

    unsafe fn show(&mut self) {
        self.dismiss();
        let id = self.tabs[self.at].id;
        security::set_active_tab(id);
        self.tabs[self.at].last = Instant::now();
        self.ensure_live(self.at);
        self.layout();
        self.refresh();
        self.changed();
        if self.cur().url.is_empty() {
            self.post(json!({"kind": "focus", "field": "query"}));
        } else if self.cur().live {
            cef::vesper_cef_focus(self.cur().id);
        }
    }

    unsafe fn select(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        if i != self.at {
            self.tabs[self.at].last = Instant::now();
            self.at = i;
            self.show();
        } else {
            self.dismiss();
        }
    }

    unsafe fn add(&mut self, l: Link) {
        if self.tabs.len() >= 80 {
            self.notice("The 80-tab limit has been reached.");
            return;
        }
        self.tabs[self.at].last = Instant::now();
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
            self.ui.fullscreen(false);
        }
        let t = self.tabs.remove(i);
        if t.live {
            cef::vesper_cef_close_tab(t.id);
        }
        if !t.url.is_empty() {
            self.closed.push_front(Link::new(&t.title, &t.url));
            self.closed.truncate(50);
        }
        if self.tabs.is_empty() {
            self.seq += 1;
            self.tabs.push(Tab::blank(self.seq));
        }
        if active {
            self.at = i.min(self.tabs.len() - 1);
            self.show();
        } else {
            if i < self.at {
                self.at -= 1;
            }
            self.refresh();
            self.changed();
        }
    }

    unsafe fn pin(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let selected = self.cur().id;
        let mut t = self.tabs.remove(i);
        t.pinned = !t.pinned;
        let boundary = self.tabs.iter().take_while(|x| x.pinned).count();
        self.tabs.insert(boundary, t);
        self.at = self.index(selected).unwrap_or(0);
        self.dismiss();
        self.changed();
        self.refresh();
    }

    unsafe fn navigate(&mut self, input: &str) {
        let Some(url) = cef::resolve(input, self.p.prefs.engine, true) else {
            self.notice("Enter an HTTP or HTTPS address or a search term.");
            return;
        };
        self.dismiss();
        let t = &mut self.tabs[self.at];
        t.url = url.clone();
        t.title.clear();
        t.loading = true;
        t.unsafe_request = false;
        t.media = false;
        t.last = Instant::now();
        if t.live {
            let u = cef::cstr(&url);
            cef::vesper_cef_navigate(t.id, u.as_ptr());
        } else {
            self.ensure_live(self.at);
        }
        self.layout();
        self.refresh();
        self.changed();
        if self.cur().live {
            cef::vesper_cef_focus(self.cur().id);
        }
    }

    unsafe fn run_memory_saver(&mut self) {
        let high = saver::pressure();
        let Some(delay) = self.p.prefs.saver.minutes(high) else {
            return;
        };
        let mut sent = 0;
        let eligible_src = include_str!("../ui/eligible.js");
        for i in 0..self.tabs.len() {
            let t = &self.tabs[i];
            if i == self.at
                || !t.live
                || !t.created
                || t.url.is_empty()
                || t.loading
                || t.pinned
                || t.discarded
                || t.unsafe_request
                || t.media
                || t.probing
                    .is_some_and(|st| st.elapsed() < Duration::from_secs(10))
                || t.last.elapsed() < Duration::from_secs(delay * 60)
                || saver::matches_site(&t.url, &self.p.prefs.exceptions)
            {
                continue;
            }
            self.seq += 1;
            let nonce = self.seq ^ (now_ms() as u64);
            let id = self.tabs[i].id;
            self.tabs[i].probe_nonce = Some(nonce);
            self.tabs[i].probing = Some(Instant::now());
            let js = format!(
                "try{{const __r=({eligible_src});console.debug('__VSP_{nonce}:'+JSON.stringify(__r));}}catch{{console.debug('__VSP_{nonce}:null');}}"
            );
            let c = cef::cstr(&js);
            cef::vesper_cef_exec_js(id, c.as_ptr());
            sent += 1;
            if sent == 8 {
                break;
            }
        }
    }

    unsafe fn finish_probe(&mut self, tab_id: u64, msg: &str) {
        let Some(i) = self.index(tab_id) else {
            return;
        };
        let Some(nonce) = self.tabs[i].probe_nonce else {
            return;
        };
        let prefix = format!("__VSP_{nonce}:");
        let Some(payload) = msg.strip_prefix(&prefix) else {
            return;
        };
        self.tabs[i].probe_nonce = None;
        self.tabs[i].probing = None;
        let Ok(pos) = serde_json::from_str::<[i32; 2]>(payload) else {
            return;
        };
        if i == self.at
            || !self.tabs[i].live
            || self.tabs[i].pinned
            || self.tabs[i].loading
            || self.tabs[i].unsafe_request
            || self.tabs[i].media
            || saver::matches_site(&self.tabs[i].url, &self.p.prefs.exceptions)
        {
            return;
        }
        cef::vesper_cef_close_tab(self.tabs[i].id);
        self.seq += 1;
        let new_id = self.seq;
        let url = self.tabs[i].url.clone();
        let icon = self.tabs[i].icon.clone();
        let t = &mut self.tabs[i];
        t.id = new_id;
        t.live = false;
        t.created = false;
        t.discarded = true;
        t.loading = false;
        t.scroll = Some((url, pos));
        self.refresh();
        if !icon.is_empty() {
            self.post(json!({"kind": "icon", "id": new_id, "icon": icon}));
        }
    }

    unsafe fn restore_scroll(&mut self, i: usize) {
        let t = &mut self.tabs[i];
        if let Some((url, [x, y])) = t.scroll.take() {
            if url == t.url && (x != 0 || y != 0) && t.live {
                let js = format!("window.scrollTo({x},{y});");
                let c = cef::cstr(&js);
                cef::vesper_cef_exec_js(t.id, c.as_ptr());
            }
        }
    }

    unsafe fn notice(&self, text: &str) {
        let w = native::wide(text);
        MessageBoxW(self.ui.h, w.as_ptr(), w!("Vesper"), MB_OK);
    }

    unsafe fn close_or_tray(&mut self) {
        if self.p.prefs.tray {
            self.dismiss();
            self.save();
            self.ui.tray_add();
            ShowWindow(self.ui.h, SW_HIDE);
            self.layout();
            self.refresh();
        } else {
            self.begin_quit();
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

    unsafe fn begin_quit(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.ui.tray_remove();
        self.save();
        if let Some(w) = self.writer.take() {
            let _ = w.finish();
        }
        if cef::vesper_cef_open_count() == 0 {
            cef::vesper_cef_quit_loop();
        } else {
            cef::vesper_cef_close_all();
        }
    }

    unsafe fn command(&mut self, k: &str) {
        let n = self.tabs.len();
        match k {
            "exit" => self.close_or_tray(),
            "quit" => self.begin_quit(),
            "menu" => self.open_panel("menu"),
            "min" => {
                ShowWindow(self.ui.h, SW_MINIMIZE);
            }
            "max" => self.ui.maximize(),
            "drag" => {
                ReleaseCapture();
                SendMessageW(self.ui.h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            }
            "full" => {
                let on = !self.ui.full;
                self.ui.fullscreen(on);
                self.layout();
                self.refresh();
            }
            "add" => self.add(Link::default()),
            "close" => self.close(self.at),
            "reopen" => {
                if let Some(l) = self.closed.pop_front() {
                    self.add(l);
                }
            }
            "next" if n > 1 => self.select((self.at + 1) % n),
            "prev" if n > 1 => self.select((self.at + n - 1) % n),
            "back" if self.cur().live => cef::vesper_cef_nav_cmd(self.cur().id, 0),
            "forward" if self.cur().live => cef::vesper_cef_nav_cmd(self.cur().id, 1),
            "reload" if self.cur().live => {
                cef::vesper_cef_nav_cmd(self.cur().id, if self.cur().loading { 4 } else { 2 });
            }
            "hard" if self.cur().live => cef::vesper_cef_nav_cmd(self.cur().id, 3),
            "in" if self.cur().live => cef::vesper_cef_set_zoom(self.cur().id, 0.5, 0),
            "out" if self.cur().live => cef::vesper_cef_set_zoom(self.cur().id, -0.5, 0),
            "reset" if self.cur().live => cef::vesper_cef_set_zoom(self.cur().id, 0.0, 1),
            "home" => {
                let pinned = self.cur().pinned;
                if self.cur().live {
                    cef::vesper_cef_close_tab(self.cur().id);
                }
                self.seq += 1;
                self.ui.fullscreen(false);
                self.tabs[self.at] = Tab::blank(self.seq);
                self.tabs[self.at].pinned = pinned;
                self.show();
            }
            "bookmark" => {
                let url = self.cur().url.clone();
                if url.is_empty() {
                    return;
                }
                if let Some(pos) = self.p.favorites.iter().position(|l| l.url == url) {
                    self.p.favorites.remove(pos);
                } else {
                    let title = if self.cur().title.is_empty() {
                        url.clone()
                    } else {
                        self.cur().title.clone()
                    };
                    self.p.favorites.insert(0, Link::new(&title, &url));
                    self.p.favorites.truncate(300);
                }
                self.changed();
                self.refresh();
            }
            "address" => {
                self.dismiss();
                self.post(json!({"kind": "focus", "field": "address"}));
            }
            "escape" => {
                if !self.panel.is_empty() {
                    self.dismiss();
                } else if self.ui.full {
                    self.ui.fullscreen(false);
                    self.layout();
                    self.refresh();
                } else if self.cur().live && self.cur().loading {
                    cef::vesper_cef_nav_cmd(self.cur().id, 4);
                }
            }
            "dismiss" => self.dismiss(),
            "settings" | "notes" | "links" | "engine" | "history" | "favorites" | "downloads" => {
                self.open_panel(k);
            }
            "pick" => {
                if let Some(src) = native::pick_image(self.ui.h) {
                    if let Some(ext) = src
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|s| s.to_ascii_lowercase())
                    {
                        if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp")
                            && fs::metadata(&src).is_ok_and(|m| m.len() <= 64 * 1024 * 1024)
                        {
                            let dst = self.root.join("images").join(format!("custom.{ext}"));
                            if fs::copy(&src, &dst).is_ok() {
                                self.p.prefs.custom = ext;
                                self.p.prefs.wallpaper = 4;
                                self.changed();
                                self.refresh();
                                self.post(json!({"kind": "custom"}));
                            }
                        }
                    }
                }
            }
            "clear" => {
                self.p.history.clear();
                self.closed.clear();
                self.changed();
                self.open_panel("history");
            }
            s if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {
                let idx = (s.as_bytes()[0] - b'1') as usize;
                if idx < n {
                    self.select(idx);
                }
            }
            _ => {}
        }
    }

    unsafe fn handle_ui_msg(&mut self, v: Value) {
        let action = v["action"].as_str().unwrap_or("");
        let s = v["value"].as_str().unwrap_or("");
        let id = v["id"].as_u64().unwrap_or(0);
        match action {
            "go" => self.navigate(s),
            "new" => {
                if cef::is_site(s) {
                    self.add(Link::new("", s));
                }
            }
            "tab" => {
                if let Some(i) = self.index(id) {
                    match s {
                        "select" => self.select(i),
                        "pin" => self.pin(i),
                        "remove" => {
                            self.dismiss();
                            self.close(i);
                        }
                        "duplicate" => {
                            let l = Link::new(&self.tabs[i].title, &self.tabs[i].url);
                            self.dismiss();
                            self.add(l);
                        }
                        "mute" => {
                            let m = !self.tabs[i].muted;
                            self.tabs[i].muted = m;
                            if self.tabs[i].live {
                                cef::vesper_cef_set_muted(self.tabs[i].id, if m { 1 } else { 0 });
                            }
                            self.dismiss();
                            self.refresh();
                        }
                        "others" => {
                            let keep_id = self.tabs[i].id;
                            for t in &self.tabs {
                                if t.id != keep_id && t.live {
                                    cef::vesper_cef_close_tab(t.id);
                                }
                            }
                            self.tabs.retain(|t| t.id == keep_id);
                            self.at = 0;
                            self.dismiss();
                            self.show();
                        }
                        "menu" => self.open_panel("tab"),
                        _ => {}
                    }
                }
            }
            "exception" => {
                let Some(domain) = saver::host(s) else {
                    self.post(json!({"kind": "badSite"}));
                    return;
                };
                let list = &mut self.p.prefs.exceptions;
                if v["remove"] == true {
                    list.retain(|x| x != &domain);
                } else if !list.contains(&domain) {
                    if list.len() >= 100 {
                        self.post(json!({"kind": "badSite"}));
                        return;
                    }
                    list.push(domain);
                    list.sort();
                }
                self.changed();
                self.refresh();
                self.post(json!({"kind": "exceptions"}));
            }
            "options" => {
                if let Ok(mut o) = serde_json::from_value::<profile::Options>(v["value"].clone()) {
                    o.custom = self.p.prefs.custom.clone();
                    o.exceptions = self.p.prefs.exceptions.clone();
                    o.sanitize();
                    if o.hello_lock
                        && !self.p.prefs.hello_lock
                        && !security::verify_windows_hello(self.ui.h)
                    {
                        o.hello_lock = false;
                    }
                    if o.memory_history && !self.p.prefs.memory_history {
                        self.p.history.clear();
                        self.closed.clear();
                    }
                    security::sync_flags(&o);
                    self.p.prefs = o;
                    self.changed();
                    self.refresh();
                }
            }
            "notesChanged" => {
                self.p.notes = s.chars().take(100000).collect();
                self.changed();
            }
            "vault_status" => {
                self.send_vault(false);
            }
            "vault_unlock" => {
                if self.vault_unlocked || security::verify_windows_hello(self.ui.h) {
                    self.vault_unlocked = true;
                    self.send_vault(false);
                } else {
                    self.send_vault(true);
                }
            }
            "vault_lock" => {
                self.vault_unlocked = false;
                self.send_vault(false);
            }
            "vault_save" => {
                if !self.vault_unlocked {
                    self.send_vault(true);
                    return;
                }
                let site: String = v["site"].as_str().unwrap_or("").trim().chars().take(256).collect();
                let username: String = v["username"].as_str().unwrap_or("").trim().chars().take(256).collect();
                let password: String = v["password"].as_str().unwrap_or("").chars().take(512).collect();
                if site.is_empty() || password.is_empty() {
                    return;
                }
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                if id != 0 {
                    if let Some(entry) = self.vault.iter_mut().find(|e| e.id == id) {
                        entry.site = site;
                        entry.username = username;
                        entry.password = password;
                        entry.updated = now;
                    }
                } else if self.vault.len() < 500 {
                    let next_id = self.vault.iter().map(|e| e.id).max().unwrap_or(0) + 1;
                    self.vault.push(profile::VaultEntry {
                        id: next_id,
                        site,
                        username,
                        password,
                        updated: now,
                    });
                }
                let _ = profile::save_vault(&self.root, &self.vault);
                self.send_vault(false);
            }
            "vault_delete" => {
                if !self.vault_unlocked {
                    self.send_vault(true);
                    return;
                }
                self.vault.retain(|e| e.id != id);
                let _ = profile::save_vault(&self.root, &self.vault);
                self.send_vault(false);
            }
            "remove" => {
                let list = if self.panel == "history" {
                    &mut self.p.history
                } else {
                    &mut self.p.favorites
                };
                list.retain(|l| l.url != s);
                self.changed();
                self.refresh();
                let name = self.panel.clone();
                if name == "history" || name == "favorites" {
                    self.post(json!({
                        "kind": "library",
                        "name": name,
                        "history": self.p.history,
                        "favorites": self.p.favorites,
                        "closed": !self.closed.is_empty()
                    }));
                }
            }
            "shortcut" => {
                let i = id as usize;
                if i <= self.p.shortcuts.len() && i < 6 {
                    if v["remove"] == true {
                        if i < self.p.shortcuts.len() {
                            self.p.shortcuts.remove(i);
                        }
                    } else {
                        let Some(url) = cef::resolve(s, self.p.prefs.engine, false) else {
                            self.post(json!({"kind": "invalid"}));
                            return;
                        };
                        let mut name = v["title"]
                            .as_str()
                            .unwrap_or("")
                            .trim()
                            .chars()
                            .take(30)
                            .collect::<String>();
                        if name.is_empty() {
                            name = url::Url::parse(&url)
                                .ok()
                                .and_then(|u| u.host_str().map(str::to_owned))
                                .unwrap_or_default();
                        }
                        let link = Link::new(&name, &url);
                        if i == self.p.shortcuts.len() {
                            self.p.shortcuts.push(link);
                        } else {
                            self.p.shortcuts[i] = link;
                        }
                    }
                    self.changed();
                    self.refresh();
                    self.open_panel("links");
                }
            }
            "warm" => {}
            _ => self.command(action),
        }
    }

    unsafe fn handle(&mut self, e: Event) {
        match e {
            Event::Layout => {
                self.layout();
                self.refresh();
            }
            Event::Timer(1) => self.run_memory_saver(),
            Event::Timer(2) => {
                KillTimer(self.ui.h, 2);
                if self.dirty {
                    self.save();
                }
            }
            Event::Timer(_) => {}
            Event::CloseRequest => self.close_or_tray(),
            Event::TrayOpen => self.restore_from_tray(),
            Event::Quit => self.begin_quit(),
            Event::Notice(s) => self.notice(&s),
            Event::Command(c) => self.command(c),
            Event::Cef(tab_id, kind, text) => {
                if kind == 10 {
                    if let Ok(v) = serde_json::from_str::<Value>(&text) {
                        self.handle_ui_msg(v);
                    }
                    return;
                }
                if tab_id == 0 {
                    if kind == 1 {
                        self.layout();
                    } else if kind == 5 && text.starts_with("0,") && !self.shell_ready {
                        self.shell_ready = true;
                        self.layout();
                        self.refresh();
                    } else if kind == 2 && self.closing && cef::vesper_cef_open_count() == 0 {
                        cef::vesper_cef_quit_loop();
                    }
                    return;
                }
                if kind == 2 && self.closing && cef::vesper_cef_open_count() == 0 {
                    cef::vesper_cef_quit_loop();
                    return;
                }
                if kind == 7 {
                    if let Some((name, st)) = text.split_once('|') {
                        if let Some(pos) = self.downloads.iter().position(|(n, _)| n == name) {
                            self.downloads[pos].1 = st.into();
                        } else {
                            self.downloads.push_front((name.into(), st.into()));
                            self.downloads.truncate(20);
                        }
                        self.push_downloads();
                    }
                    return;
                }
                if kind == 9 {
                    if cef::is_site(&text) {
                        self.add(Link::new("", &text));
                    }
                    return;
                }
                if let Some(i) = self.index(tab_id) {
                    match kind {
                        1 => {
                            self.tabs[i].created = true;
                            self.layout();
                        }
                        2 => {
                            self.tabs[i].live = false;
                            self.tabs[i].created = false;
                        }
                        3 => {
                            self.tabs[i].title = text.chars().take(256).collect();
                            self.refresh();
                        }
                        4 => {
                            if cef::is_site(&text) {
                                self.tabs[i].url = text.clone();
                                if !self.p.prefs.memory_history {
                                    let title = if self.tabs[i].title.is_empty() {
                                        text.clone()
                                    } else {
                                        self.tabs[i].title.clone()
                                    };
                                    self.p.history.retain(|l| l.url != text);
                                    self.p.history.insert(0, Link::new(&title, &text));
                                    self.p.history.truncate(300);
                                    self.changed();
                                }
                                self.refresh();
                            }
                        }
                        5 => {
                            let parts: Vec<_> = text.split(',').collect();
                            if parts.len() == 3 {
                                let was_loading = self.tabs[i].loading;
                                self.tabs[i].loading = parts[0] == "1";
                                self.tabs[i].can_back = parts[1] == "1";
                                self.tabs[i].can_fwd = parts[2] == "1";
                                if was_loading && !self.tabs[i].loading {
                                    self.restore_scroll(i);
                                }
                                self.refresh();
                            }
                        }
                        8 => {
                            if text == "post" {
                                self.tabs[i].unsafe_request = true;
                            } else if text == "media_on" || text == "media" {
                                self.tabs[i].media = true;
                            } else if text == "media_off" {
                                self.tabs[i].media = false;
                            }
                        }
                        11 => {
                            if cef::is_site(&text) {
                                self.tabs[i].icon = text.clone();
                                self.post(json!({"kind": "icon", "id": tab_id, "icon": text}));
                            }
                        }
                        12 => self.finish_probe(tab_id, &text),
                        _ => {}
                    }
                }
            }
        }
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
}

unsafe fn pump_until(timeout_sec: u64, mut cond: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed().as_secs() < timeout_sec {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        drain_events();
        cef::vesper_cef_do_work();
        if cond() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

unsafe fn sample_observer(state: &str) -> Result<(), String> {
    let signal = PathBuf::from(env::var_os("VR_SIGNAL").ok_or("no VR_SIGNAL")?);
    let (tabs, discarded) = APP.with(|c| {
        let b = c.borrow();
        let app = b.as_ref().unwrap();
        (
            app.tabs.len(),
            app.tabs.iter().filter(|t| t.discarded && !t.live).count(),
        )
    });
    let text = format!("state={state} tabs={tabs} asleep=0 discarded={discarded}");
    let tmp = signal.with_extension("tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &signal).map_err(|e| e.to_string())?;
    if !pump_until(30, || !signal.exists()) {
        return Err(format!("sampler timeout at {state}"));
    }
    Ok(())
}

unsafe fn run_bench(trial: &str, start: Instant) -> i32 {
    use std::io::Write;
    let origin = env::var("VR_URL").unwrap();
    let log_path = env::var_os("VR_LOG").unwrap();
    let vr_start: u128 = env::var("VR_START")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(now_ms);
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .unwrap();
    let mut write_log = |line: &str| {
        let _ = writeln!(log, "Rust {trial} {line}");
    };

    let res: Result<(), String> = (|| {
        // Wait for HTML shell UI to load via https://vesper.internal/index.html
        if !pump_until(30, || {
            APP.with(|c| c.borrow().as_ref().is_some_and(|a| a.shell_ready))
        }) {
            return Err("shell UI timeout".into());
        }
        write_log(&format!(
            "render={} internal={}",
            now_ms().saturating_sub(vr_start),
            start.elapsed().as_millis()
        ));

        // Navigate tab 1
        let t0 = Instant::now();
        let url1 = format!("{origin}1");
        APP.with(|c| c.borrow_mut().as_mut().unwrap().navigate(&url1));
        if !pump_until(30, || {
            APP.with(|c| {
                let b = c.borrow();
                let t = &b.as_ref().unwrap().tabs[0];
                t.created && !t.loading && t.title == "p1"
            })
        }) {
            return Err("first tab load timeout".into());
        }
        write_log(&format!(
            "first={} overall={}",
            t0.elapsed().as_millis(),
            now_ms().saturating_sub(vr_start)
        ));
        if trial != "smoke" {
            sample_observer("one")?;
        }
        let count = match trial {
            "saver50" => 50,
            "saver" => 20,
            _ => 3,
        };
        let mut next_ms = Vec::new();
        for i in 2..=count {
            let ti = Instant::now();
            let u = format!("{origin}{i}");
            let expected = format!("p{i}");
            APP.with(|c| c.borrow_mut().as_mut().unwrap().add(Link::new("", &u)));
            if !pump_until(30, || {
                APP.with(|c| {
                    let b = c.borrow();
                    let t = b.as_ref().unwrap().tabs.last().unwrap();
                    t.created && !t.loading && t.title == expected
                })
            }) {
                return Err(format!("tab {i} timeout"));
            }
            next_ms.push(ti.elapsed().as_millis().to_string());
            if trial != "smoke" && matches!(i, 10 | 20 | 50) {
                sample_observer(&format!("open{i}"))?;
            }
        }
        write_log(&format!("next={}", next_ms.join(",")));

        if trial == "saver" || trial == "saver50" {
            // Pin tab 1 and age all tabs so Memory Saver discards background tabs in batches of 8.
            APP.with(|c| {
                let mut b = c.borrow_mut();
                let a = b.as_mut().unwrap();
                a.pin(1);
                for t in &mut a.tabs {
                    t.last = Instant::now() - Duration::from_secs(3600);
                }
            });
            let deadline = Instant::now();
            while cef::vesper_cef_open_count() > 3 {
                if deadline.elapsed().as_secs() > 30 {
                    return Err(format!(
                        "discard timeout open={}",
                        cef::vesper_cef_open_count()
                    ));
                }
                APP.with(|c| c.borrow_mut().as_mut().unwrap().run_memory_saver());
                let tick = Instant::now();
                pump_until(2, || {
                    tick.elapsed() >= Duration::from_millis(200) || cef::vesper_cef_open_count() <= 3
                });
            }
            sample_observer("saved")?;
            let wait5 = Instant::now();
            pump_until(6, || wait5.elapsed() >= Duration::from_secs(5));
            sample_observer("savedLater")?;

            // Reload discarded tab 2
            let tr = Instant::now();
            let expected = APP.with(|c| c.borrow().as_ref().unwrap().tabs[2].title.clone());
            APP.with(|c| c.borrow_mut().as_mut().unwrap().select(2));
            if !pump_until(30, || {
                APP.with(|c| {
                    let b = c.borrow();
                    let t = &b.as_ref().unwrap().tabs[2];
                    t.created && !t.loading && !t.discarded && t.title == expected
                })
            }) {
                return Err("reload discarded tab timeout".into());
            }
            let discarded = APP.with(|c| {
                c.borrow()
                    .as_ref()
                    .unwrap()
                    .tabs
                    .iter()
                    .filter(|t| t.discarded)
                    .count()
            });
            write_log(&format!(
                "discarded={discarded} pinned=kept reload={}",
                tr.elapsed().as_millis()
            ));
        }

        // Close down to 1 tab
        APP.with(|c| {
            let mut b = c.borrow_mut();
            let a = b.as_mut().unwrap();
            while a.tabs.len() > 1 {
                a.close(1);
            }
        });
        pump_until(15, || cef::vesper_cef_open_count() <= 2);
        if trial != "smoke" {
            sample_observer("backToOne")?;
        }
        Ok(())
    })();

    APP.with(|c| {
        if let Some(a) = c.borrow_mut().as_mut() {
            a.closing = true;
            if let Some(w) = a.writer.take() {
                let _ = w.finish();
            }
        }
    });
    cef::vesper_cef_close_all();
    pump_until(10, || cef::vesper_cef_open_count() == 0);

    match res {
        Ok(()) => {
            write_log("OK");
            0
        }
        Err(e) => {
            write_log(&format!("FAIL {e}"));
            1
        }
    }
}

#[no_mangle]
pub extern "C" fn RunWinMain(
    h_instance: *mut c_void,
    _lp_cmd_line: *mut u16,
    _n_cmd_show: c_int,
    sandbox_info: *mut c_void,
    _version_info: *mut c_void,
) -> c_int {
    let start = Instant::now();
    unsafe {
        // CEF subprocesses (renderer / gpu / utility) exit here with active Chromium sandbox!
        let sub = cef::vesper_cef_execute_process(h_instance, sandbox_info);
        if sub >= 0 {
            return sub;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let trial = env::var("VESPER_TRIAL").ok();
        let bench = trial.is_some();

        if !bench {
            let mutex = CreateMutexW(null(), 0, w!("Local\\VesperCef050"));
            if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
                let h = FindWindowW(w!("VesperCef050Window"), null());
                if !h.is_null() {
                    PostMessageW(h, native::WM_WAKE_TRAY, 0, 0);
                    ShowWindow(h, SW_SHOW);
                    if IsIconic(h) != 0 {
                        ShowWindow(h, SW_RESTORE);
                    }
                    SetForegroundWindow(h);
                }
                return 0;
            }
        }

        let base = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let root = if bench {
            base.join("VesperBench")
                .join("RustCef050")
                .join(format!("{}-{}", std::process::id(), now_ms()))
        } else {
            base.join("VesperCef050")
        };
        if fs::create_dir_all(root.join("images")).is_err() {
            return 1;
        }
        let Ok(p) = Profile::load(&root) else {
            MessageBoxW(null_mut(), w!("Cannot read the profile."), w!("Vesper"), MB_OK);
            return 1;
        };
        security::sync_flags(&p.prefs);
        if !bench && p.prefs.hello_lock && !security::verify_windows_hello(null_mut()) {
            return 0;
        }

        // Register embedded UI HTML/CSS/JS and image directories for https://vesper.internal/*
        let html = include_str!("../ui/index.html")
            .replace("/*STYLE*/", include_str!("../ui/style.css"))
            .replace("/*SCRIPT*/", include_str!("../ui/view.js"));
        let builtin_dir = env::current_exe()
            .unwrap_or_default()
            .with_file_name("images");
        let local_dir = root.join("images");
        let c_builtin = cef::cstr(&builtin_dir.to_string_lossy());
        let c_local = cef::cstr(&local_dir.to_string_lossy());
        cef::vesper_cef_set_shell_assets(
            html.as_ptr() as *const c_char,
            html.len(),
            c_builtin.as_ptr(),
            c_local.as_ptr(),
        );

        let cache = root.join("CefCache");
        let _ = fs::create_dir_all(&cache);
        let c_cache = cef::cstr(&cache.to_string_lossy());
        if cef::vesper_cef_init(
            h_instance,
            c_cache.as_ptr(),
            sandbox_info,
            on_cef_event,
            on_cef_policy,
            on_cef_key,
        ) == 0
        {
            MessageBoxW(
                null_mut(),
                w!("Could not initialize CEF runtime."),
                w!("Vesper"),
                MB_OK | MB_ICONERROR,
            );
            return 1;
        }

        let ui = Window::new();
        MAIN_HWND.store(ui.h as isize, Ordering::Release);
        let writer = Some(Writer::new(root.clone(), ui.h));

        let mut tabs: Vec<_> = p
            .tabs
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, l)| Tab::new(i as u64 + 1, l))
            .collect();
        if tabs.is_empty() {
            tabs.push(Tab::blank(1));
        }
        let at = p.selected.min(tabs.len() - 1);
        let seq = tabs.len() as u64;
        security::set_active_tab(tabs[at].id);

        let mut r = RECT::default();
        GetClientRect(ui.h, &mut r);
        let c_shell = cef::cstr(SHELL_URL);
        cef::vesper_cef_create_tab(
            0,
            1,
            ui.h as *mut c_void,
            0,
            0,
            r.right.max(1),
            r.bottom.max(1),
            c_shell.as_ptr(),
        );

        let vault = profile::load_vault(&root);
        let app = App {
            ui,
            root: root.clone(),
            p,
            vault,
            vault_unlocked: false,
            writer,
            tabs,
            closed: VecDeque::new(),
            downloads: VecDeque::new(),
            at,
            seq,
            panel: String::new(),
            shell_ready: false,
            dirty: false,
            closing: false,
        };
        let hwnd = app.ui.h;
        APP.with(|c| *c.borrow_mut() = Some(app));
        ShowWindow(hwnd, if bench { SW_SHOWNOACTIVATE } else { SW_SHOW });

        let code = if let Some(t) = trial {
            run_bench(&t, start)
        } else {
            cef::vesper_cef_run_loop();
            0
        };

        let app = APP.with(|c| c.borrow_mut().take());
        if let Some(mut app) = app {
            app.ui.tray_remove();
            DestroyWindow(app.ui.h);
        }
        cef::vesper_cef_shutdown();
        if bench {
            let _ = fs::remove_dir_all(&root);
        }
        code
    }
}
