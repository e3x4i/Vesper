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

fn vault_summary(e: &profile::VaultEntry) -> Value {
    json!({"id":e.id, "site":e.site, "username":e.username, "updated":e.updated})
}

fn fill_origin(site: &str, current: &str) -> Option<String> {
    if !cef::is_site(current) { return None; }
    let page = url::Url::parse(current).ok()?;
    let host = saver::host(site)?;
    let name = page.host_str()?;
    if page.scheme() != "https" || !(name == host || name.strip_prefix("www.") == Some(host.as_str())) {
        return None;
    }
    Some(page.origin().ascii_serialization())
}

const LOGIN_SCRIPT: &str = include_str!("../ui/login.js");

fn login_site(u: &url::Url) -> Option<String> {
    if !cef::is_site(u.as_str()) { return None; }
    let origin = u.origin().ascii_serialization();
    Some(origin.strip_prefix("https://").unwrap_or(&origin).to_owned())
}

fn login_origin(site: &str, current: &str) -> Option<String> {
    let page = url::Url::parse(current).ok()?;
    let site = if site.contains("://") { site.to_string() } else { format!("https://{site}") };
    let saved = url::Url::parse(&site).ok()?;
    if page.scheme() != "https" || page.host_str().is_none() || page.origin() != saved.origin()
        || !page.username().is_empty() || page.password().is_some() { return None; }
    Some(page.origin().ascii_serialization())
}

fn login_accounts(vault: &[profile::VaultEntry], url: &str) -> Vec<(u64,String)> {
    vault.iter().filter(|e| !e.password.is_empty() && login_origin(&e.site,url).is_some())
        .map(|e| (e.id,e.username.clone())).collect()
}

const SHELL_URL: &str = "https://vesper.internal/index.html";
const POPUP_URL: &str = "https://vesper.internal/index.html?popup=1";
const POPUP_ID: u64 = u64::MAX - 1;

pub enum Event {
    Layout,
    PopupBlur,
    Timer(usize),
    CloseRequest,
    TrayOpen,
    Quit,
    Notice(String),
    UpdateReady(String),
    UpdateDownloaded(PathBuf),
    OpenUrl(String),
    Command(&'static str),
    Cef(u64, c_int, String),
}

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        psz_agent: *const u16,
        dw_access_type: u32,
        psz_proxy: *const u16,
        psz_proxy_bypass: *const u16,
        dw_flags: u32,
    ) -> *mut c_void;
    fn WinHttpConnect(
        h_session: *mut c_void,
        pswz_server_name: *const u16,
        n_server_port: u16,
        dw_reserved: u32,
    ) -> *mut c_void;
    fn WinHttpOpenRequest(
        h_connect: *mut c_void,
        pwsz_verb: *const u16,
        pwsz_object_name: *const u16,
        pwsz_version: *const u16,
        pwsz_referrer: *const u16,
        ppwsz_accept_types: *const *const u16,
        dw_flags: u32,
    ) -> *mut c_void;
    fn WinHttpSendRequest(
        h_request: *mut c_void,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        lp_optional: *mut c_void,
        dw_optional_length: u32,
        dw_total_length: u32,
        dw_context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(h_request: *mut c_void, lp_reserved: *mut c_void) -> i32;
    fn WinHttpReadData(
        h_request: *mut c_void,
        lp_buffer: *mut c_void,
        dw_number_of_bytes_to_read: u32,
        lpdw_number_of_bytes_read: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(h_internet: *mut c_void) -> i32;
}

fn parse_ver(s: &str) -> (u32, u32, u32) {
    let mut parts = s.trim().trim_start_matches(['v', 'V']).split('.');
    let a = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let b = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let c = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (a, b, c)
}

fn check_latest_release() -> Option<String> {
    unsafe {
        let agent = native::wide(concat!("Vesper/", env!("CARGO_PKG_VERSION")));
        let session = WinHttpOpen(agent.as_ptr(), 4, null(), null(), 0);
        if session.is_null() {
            return None;
        }
        let host = native::wide("api.github.com");
        let conn = WinHttpConnect(session, host.as_ptr(), 443, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }
        let verb = native::wide("GET");
        let path = native::wide("/repos/e3x4i/Vesper/releases/latest");
        let req = WinHttpOpenRequest(
            conn,
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            0x00800000,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return None;
        }
        let hdr = native::wide("Accept: application/vnd.github+json\r\n");
        let ok = WinHttpSendRequest(
            req,
            hdr.as_ptr(),
            (hdr.len() - 1) as u32,
            null_mut(),
            0,
            0,
            0,
        ) != 0
            && WinHttpReceiveResponse(req, null_mut()) != 0;
        let mut body = Vec::new();
        if ok {
            let mut buf = [0u8; 4096];
            loop {
                let mut read: u32 = 0;
                if WinHttpReadData(req, buf.as_mut_ptr() as _, buf.len() as u32, &mut read) == 0
                    || read == 0
                {
                    break;
                }
                body.extend_from_slice(&buf[..read as usize]);
                if body.len() > 65536 {
                    break;
                }
            }
        }
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        let v: Value = serde_json::from_slice(&body).ok()?;
        let tag = v["tag_name"].as_str()?.trim_start_matches(['v', 'V']);
        if parse_ver(tag) > parse_ver(env!("CARGO_PKG_VERSION")) {
            Some(tag.to_string())
        } else {
            None
        }
    }
}

fn download_installer_to_temp(ver: &str) -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let clean: String = ver
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .take(24)
        .collect();
    if clean.is_empty() {
        return None;
    }
    let url = format!(
        "https://github.com/e3x4i/Vesper/releases/download/v{clean}/Vesper-Setup-{clean}.exe"
    );
    let out = env::temp_dir().join(format!("Vesper-Setup-{clean}.exe"));
    let _ = fs::remove_file(&out);
    let status = std::process::Command::new("curl.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-sS", "-L", "-f", "--max-time", "60", "-o"])
        .arg(&out)
        .arg(&url)
        .status()
        .ok()?;
    if !status.success() {
        let _ = fs::remove_file(&out);
        return None;
    }
    let bytes = fs::read(&out).ok()?;
    if bytes.len() < 100_000 || &bytes[..2] != b"MZ" {
        let _ = fs::remove_file(&out);
        return None;
    }
    Some(out)
}

fn collect_chromium_nodes(node: &Value, out: &mut Vec<Link>) {
    if let Some(arr) = node["children"].as_array() {
        for ch in arr {
            collect_chromium_nodes(ch, out);
        }
    } else if node["type"].as_str() == Some("url") {
        if let Some(u) = node["url"].as_str() {
            if cef::is_site(u) {
                let title = node["name"].as_str().unwrap_or(u);
                out.push(Link::new(title, u));
            }
        }
    }
}

fn read_chromium_bookmarks() -> Vec<Link> {
    let mut found = Vec::new();
    let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return found;
    };
    let candidates = [
        local.join(r"Google\Chrome\User Data\Default\Bookmarks"),
        local.join(r"Microsoft\Edge\User Data\Default\Bookmarks"),
    ];
    for path in candidates {
        let Ok(raw) = fs::read(&path) else { continue };
        let Ok(v) = serde_json::from_slice::<Value>(&raw) else { continue };
        if let Some(roots) = v["roots"].as_object() {
            for (_, root_node) in roots {
                collect_chromium_nodes(root_node, &mut found);
            }
        }
    }
    found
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
                let lower = s.split(['?', '#']).next().unwrap_or(s).to_ascii_lowercase();
                let is_installer = lower.ends_with(".exe") || lower.ends_with(".msi");
                if !is_installer && security::is_risky_download(s) {
                    send(Event::Notice(
                        "Risky script download blocked. You can change this in Settings → Privacy & Security.".into(),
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
    if let Some(c) = security::match_custom_hotkey(ctrl, shift, alt, vk) {
        send(Event::Command(c));
        return 1;
    }
    let cmd: Option<&'static str> = if ctrl && !alt {
        match vk {
            84 if shift => Some("reopen"),
            84 => Some("add"),
            65 if shift => Some("tabs_search"),
            66 if shift => Some("bookmarks_bar"),
            87 | 115 => Some("close"),
            69 | 75 | 76 => Some("address"),
            188 => Some("settings"),
            82 if shift => Some("hard"),
            116 => Some("hard"),
            82 => Some("reload"),
            72 => Some("history"),
            70 => Some("find"),
            78 if shift => Some("incognito"),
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
    } else if ctrl && alt {
        match vk {
            83 => Some("sidebar_compact"),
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
        if security::is_hotkey_overridden(c) {
            return 0;
        }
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
    audible: bool,
    muted: bool,
    pinned: bool,
    discarded: bool,
    unsafe_request: bool,
    media: bool,
    scroll: Option<(String, [i32; 2])>,
    probe_nonce: Option<u64>,
    probing: Option<Instant>,
    cred_nonce: u64,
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
            audible: false,
            muted: false,
            pinned: l.pinned,
            discarded: false,
            unsafe_request: false,
            media: false,
            scroll: None,
            probe_nonce: None,
            probing: None,
            cred_nonce: 0,
            last: Instant::now(),
        }
    }
    fn blank(id: u64) -> Self {
        Self::new(id, Link::default())
    }
}

struct DownloadRec {
    id: u32,
    name: String,
    status: String,
    pct: i32,
    path: String,
}

struct LoginPicker {
    tab: u64,
    nonce: u64,
    url: String,
    accounts: Vec<(u64, String)>,
}

struct LoginGrant {
    tab: u64,
    entry: u64,
    origin: String,
    verified: Instant,
}

impl LoginGrant {
    fn permits(&self, tab: u64, entry: u64, origin: &str, now: Instant) -> bool {
        self.tab == tab && self.entry == entry && self.origin == origin
            && now.duration_since(self.verified) < Duration::from_secs(20)
    }
}

struct App {
    ui: Window,
    popup: native::PopupWin,
    popup_ready: bool,
    popup_kind: String,
    pending_settings: Option<i64>,
    blurred_tab: Option<u64>,
    popup_rect: (i32, i32, i32, i32),
    popup_anchor_bottom: i32,
    popup_modal_lock: bool,
    popup_closed_at: Option<Instant>,
    root: PathBuf,
    p: Profile,
    vault: Vec<profile::VaultEntry>,
    login_picker: Option<LoginPicker>,
    login_grant: Option<LoginGrant>,
    vault_unlocked: bool,
    writer: Option<Writer>,
    tabs: Vec<Tab>,
    closed: VecDeque<Link>,
    downloads: VecDeque<DownloadRec>,
    at: usize,
    seq: u64,
    panel: String,
    panel_pending: bool,
    snap_ts: u64,
    find_open: bool,
    pending_cred: Option<(String, String, String, bool)>,
    incognito: bool,
    update_ver: String,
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

    unsafe fn post_popup(&self, v: Value) {
        if !self.popup_ready || self.closing {
            return;
        }
        let js = format!("window.__vesperRecv&&window.__vesperRecv({});", v);
        let c = cef::cstr(&js);
        cef::vesper_cef_exec_js(POPUP_ID, c.as_ptr());
    }

    unsafe fn sync_popup_theme(&self) {
        if !self.popup_ready || self.closing {
            return;
        }
        self.post_popup(json!({
            "kind": "popup_theme",
            "theme": self.p.prefs.theme,
            "accent": self.p.prefs.accent,
            "icon_pack": self.p.prefs.icon_pack,
            "hotkeys": self.p.prefs.hotkeys,
            "transitions": self.p.prefs.transitions,
            "update": self.update_ver
        }));
    }

    // Shell and web content are separate CEF surfaces. Keep both visible and live.
    unsafe fn settings_blur(&mut self, on: bool) {
        self.post(json!({"kind":"settings_blur","on":on}));
        let target = self.tabs.get(self.at).filter(|t| on && t.live && !t.url.is_empty()).map(|t| t.id);
        if let Some(old) = self.blurred_tab.take() {
            if Some(old) != target {
                let js = cef::cstr("window[Symbol.for('vesper.settings.cleanup')]?.()");
                cef::vesper_cef_exec_js(old, js.as_ptr());
            }
        }
        if let Some(id) = target {
            let js = cef::cstr(include_str!("../ui/settings-blur.js"));
            cef::vesper_cef_exec_js(id, js.as_ptr());
            self.blurred_tab = Some(id);
        }
    }

    unsafe fn leave_settings(&mut self) {
        self.pending_settings = None;
        if self.popup_kind == "settings" {
            self.settings_blur(false);
            self.vault_unlocked = false;
        }
    }

    unsafe fn close_popup(&mut self) {
        self.login_picker = None;
        self.leave_settings();
        if !self.popup_kind.is_empty() {
            self.popup_kind.clear();
            self.popup_anchor_bottom = 0;
            self.popup_closed_at = Some(Instant::now());
            self.popup.hide();
            self.post_popup(json!({"kind": "popup_clear"}));
        }
    }

    unsafe fn open_popup(&mut self, name: &str) -> bool {
        self.open_anchored_popup(name, None)
    }

    unsafe fn open_anchored_popup(
        &mut self,
        name: &str,
        anchor: Option<(f64, f64, f64, f64)>,
    ) -> bool {
        if !self.popup_ready || self.popup.h.is_null() {
            return false;
        }
        if matches!(name, "menu" | "downloads" | "favorites" | "history") {
            if self.popup_kind == name {
                self.close_popup();
                return true;
            }
            if self
                .popup_closed_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(220))
            {
                return true;
            }
        }
        let mut rc = RECT::default();
        GetClientRect(self.ui.h, &mut rc);
        let mut pt = POINT { x: 0, y: 0 };
        windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut pt);
        let d = native::dpi(self.ui.h);
        let scale = d as f64 / 96.0;
        let (base_w, base_h) = match name {
            "save_cred" => (332, 278),
            "downloads" => (
                348,
                if self.downloads.is_empty() {
                    130
                } else {
                    (66 + self.downloads.len() as i32 * 62).clamp(130, 440)
                },
            ),
            "favorites" | "history" => {
                let n = if name == "favorites" { self.p.favorites.len() } else { self.p.history.len() };
                (360, if n == 0 { 200 } else { (148 + n.min(7) as i32 * 44).clamp(200, 460) })
            }
            _ => (284, if self.update_ver.is_empty() { 476 } else { 520 }),
        };
        let pw = (base_w * d + 48) / 96;
        let ph = (base_h * d + 48) / 96;
        let margin = (12 * d + 48) / 96;
        let gap = (6 * d + 48) / 96;

        let (px, py, origin_bottom, anchor_bottom) = if let Some((ax, ay, aw, ah)) = anchor {
            let rx = (ax * scale).round() as i32;
            let ry = (ay * scale).round() as i32;
            let rw = (aw * scale).round() as i32;
            let rh = (ah * scale).round() as i32;
            if ry > rc.bottom / 2 {
                // Anchored above a Zen sidebar footer icon
                let ab = pt.y + ry - gap;
                let x = pt.x + rx.clamp(8, (rc.right - pw - 8).max(8));
                let y = (ab - ph).max(pt.y + 8);
                (x, y, true, ab)
            } else {
                // Anchored directly below a Top Bar icon
                let x = pt.x + (rx + rw - pw).clamp(8, (rc.right - pw - 8).max(8));
                let y = pt.y + ry + rh + gap;
                (x, y, false, 0)
            }
        } else if matches!(name, "downloads" | "favorites" | "history") && self.p.prefs.sidebar {
            let ab = pt.y + rc.bottom - (46 * d + 48) / 96;
            let x = pt.x + (10 * d + 48) / 96;
            let y = (ab - ph).max(pt.y + self.top_h());
            (x, y, true, ab)
        } else {
            let x = pt.x + (rc.right - pw - margin).max(0);
            let y = pt.y + self.top_h() + gap;
            (x, y, false, 0)
        };

        self.leave_settings();
        self.popup_kind = name.into();
        self.popup_rect = (px, py, pw, ph);
        self.popup_anchor_bottom = anchor_bottom;
        let origin = if origin_bottom { "bottom" } else { "top" };
        self.sync_popup_theme();
        if name == "save_cred" {
            if let Some((site, user, _, upd)) = &self.pending_cred {
                self.post_popup(json!({
                    "kind": "panel",
                    "name": "save_cred",
                    "site": site,
                    "username": user,
                    "update": upd
                }));
            }
        } else if name == "downloads" {
            let items: Vec<_> = self
                .downloads
                .iter()
                .map(|d| json!({"id": d.id, "name": d.name, "status": d.status, "pct": d.pct, "path": d.path}))
                .collect();
            self.post_popup(json!({"kind": "dl_popup", "items": items, "origin": origin, "animate": true}));
        } else if name == "favorites" || name == "history" {
            let list = if name == "favorites" { &self.p.favorites } else { &self.p.history };
            self.post_popup(json!({"kind": "lib_popup", "name": name, "items": list, "origin": origin, "animate": true}));
        } else {
            self.post_popup(json!({"kind": "panel", "name": "menu"}));
        }
        cef::vesper_cef_resize(POPUP_ID, 0, 0, pw, ph, 1);
        self.popup.show_at(px, py, pw, ph);
        cef::vesper_cef_focus(POPUP_ID);
        true
    }

    unsafe fn open_settings_popup(&mut self, cat: i64) -> bool {
        if !self.popup_ready || self.popup.h.is_null() {
            return false;
        }
        let mut rc = RECT::default();
        GetClientRect(self.ui.h, &mut rc);
        let mut pt = POINT { x: 0, y: 0 };
        windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut pt);
        let d = native::dpi(self.ui.h);
        let pw = ((940 * d + 48) / 96).min((rc.right - (36 * d + 48) / 96).max(520));
        let ph = ((660 * d + 48) / 96).min((rc.bottom - (36 * d + 48) / 96).max(380));
        let px = pt.x + (rc.right - pw) / 2;
        let py = pt.y + (rc.bottom - ph) / 2;
        self.popup_kind = "settings".into();
        self.settings_blur(true);
        self.popup_rect = (px, py, pw, ph);
        self.popup_anchor_bottom = 0;
        self.popup.show_at(px, py, pw, ph);
        cef::vesper_cef_resize(POPUP_ID, 0, 0, pw, ph, 1);
        self.sync_popup_theme();
        self.post_popup(json!({
            "kind": "settings_popup",
            "category": cat,
            "prefs": self.p.prefs,
            "url": self.cur().url
        }));
        cef::vesper_cef_focus(POPUP_ID);
        true
    }

    unsafe fn open_tab_menu(&mut self, i: usize, cx: f64, cy: f64) {
        if !self.popup_ready || self.popup.h.is_null() || i >= self.tabs.len() {
            self.open_panel("tab");
            return;
        }
        let mut rc = RECT::default();
        GetClientRect(self.ui.h, &mut rc);
        let mut pt = POINT { x: 0, y: 0 };
        windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut pt);
        let d = native::dpi(self.ui.h);
        let scale = d as f64 / 96.0;
        let pw = (232 * d + 48) / 96;
        let ph = (240 * d + 48) / 96;
        let rel_x = ((cx * scale).round() as i32).clamp(4, (rc.right - pw - 4).max(4));
        let rel_y = ((cy * scale).round() as i32).clamp(4, (rc.bottom - ph - 4).max(4));
        let px = pt.x + rel_x;
        let py = pt.y + rel_y;
        self.leave_settings();
        let t = &self.tabs[i];
        let in_ess = !t.url.is_empty() && self.p.essentials.iter().any(|e| e.url == t.url);
        let title = if t.title.is_empty() { t.url.clone() } else { t.title.clone() };
        self.popup_kind = "tab_menu".into();
        self.popup_rect = (px, py, pw, ph);
        self.sync_popup_theme();
        self.post_popup(json!({
            "kind": "tab_menu",
            "id": t.id,
            "title": title,
            "url": t.url,
            "pinned": t.pinned,
            "loaded": t.live,
            "mute": t.muted,
            "in_ess": in_ess,
            "ess_count": self.p.essentials.len(),
            "tab_count": self.tabs.len()
        }));
        self.popup.show_at(px, py, pw, ph);
        cef::vesper_cef_resize(POPUP_ID, 0, 0, pw, ph, 1);
        cef::vesper_cef_focus(POPUP_ID);
    }

    unsafe fn left_w(&self) -> i32 {
        if self.ui.full || !self.p.prefs.sidebar {
            0
        } else {
            let base = if self.p.prefs.sidebar_compact { 58 } else { 248 };
            let d = native::dpi(self.ui.h);
            (base * d + 48) / 96
        }
    }

    unsafe fn page_pad(&self) -> i32 {
        if self.ui.full || !self.p.prefs.sidebar {
            0
        } else {
            let d = native::dpi(self.ui.h);
            (8 * d + 48) / 96
        }
    }

    unsafe fn top_h(&self) -> i32 {
        if self.ui.full {
            0
        } else {
            let mut base = if self.p.prefs.sidebar { 40 } else { 80 };
            if self.p.prefs.bookmarks_bar {
                base += 30;
            }
            if self.find_open && !self.cur().url.is_empty() {
                base += 42;
            }
            let d = native::dpi(self.ui.h);
            (base * d + 48) / 96
        }
    }

    unsafe fn layout(&self) {
        let mut r = RECT::default();
        GetClientRect(self.ui.h, &mut r);
        let active = IsWindowVisible(self.ui.h) != 0 && IsIconic(self.ui.h) == 0;
        let w = r.right.max(1);
        let h = r.bottom.max(1);
        let left = self.left_w();
        let top = self.top_h();
        let pad = self.page_pad();
        let cur = self.cur();
        let show_page = !cur.url.is_empty() && cur.live && (self.panel.is_empty() || self.panel_pending);

        // Keep shell at full window height, and punch a Win32 RGN_DIFF hole where the active
        // web tab sits so the two DirectComposition/CEF child HWNDs never overlap or Z-fight.
        let page_w = (w - left - pad).max(1);
        let page_h = (h - top - pad).max(1);
        let shell_vis = if active && (!self.ui.full || !show_page) {
            1
        } else {
            0
        };
        cef::vesper_cef_resize(0, 0, 0, w, h, shell_vis);
        cef::vesper_cef_set_shell_hole(
            w,
            h,
            left,
            top,
            page_w,
            page_h,
            if active && show_page { 1 } else { 0 },
        );

        for (i, t) in self.tabs.iter().enumerate() {
            if t.live {
                let vis = if active && show_page && i == self.at {
                    1
                } else {
                    0
                };
                cef::vesper_cef_resize(t.id, left, top, page_w, page_h, vis);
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
                    "url": t.url,
                    "discarded": t.discarded,
                    "pinned": t.pinned,
                    "loaded": t.live,
                    "loading": t.loading,
                    "asleep": false,
                    "failed": false,
                    "audio": t.audible,
                    "mute": t.muted
                })
            })
            .collect();
        let active_dl = self.downloads.iter().find(|d| d.status == "Downloading");
        let downloading = active_dl.is_some();
        let dl_pct: i32 = active_dl.map(|d| d.pct.clamp(0, 100)).unwrap_or(-1);
        let dl_done: usize = self.downloads.iter().filter(|d| d.status == "Completed").count();
        let show_find = self.find_open && !t.url.is_empty();
        let mut suggest_sites = Vec::with_capacity(64);
        for l in self.p.favorites.iter().take(40) {
            suggest_sites.push(json!({"t": l.title, "u": l.url, "f": 1}));
        }
        for l in self.p.history.iter().take(60) {
            if !self.p.favorites.iter().any(|f| f.url == l.url) {
                suggest_sites.push(json!({"t": l.title, "u": l.url, "f": 0}));
            }
        }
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
            "find": show_find,
            "downloading": downloading,
            "dl_pct": dl_pct,
            "dl_done": dl_done,
            "incognito": self.incognito,
            "update": self.update_ver,
            "prefs": self.p.prefs,
            "shortcuts": self.p.shortcuts,
            "essentials": &self.p.essentials[..self.p.essentials.len().min(12)],
            "recent_history": &self.p.history[..self.p.history.len().min(6)],
            "bookmarks": &self.p.favorites[..self.p.favorites.len().min(30)],
            "searches": &self.p.searches[..self.p.searches.len().min(60)],
            "suggest_sites": suggest_sites
        }));
        self.sync_popup_theme();
        if self.popup_kind == "settings" {
            self.post_popup(json!({
                "kind": "popup_prefs",
                "prefs": self.p.prefs,
                "url": t.url
            }));
        }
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
        let items: Vec<Value> = if self.vault_unlocked {
            self.vault.iter().map(vault_summary).collect()
        } else {
            Vec::new()
        };
        let msg = json!({
            "kind": "vault",
            "unlocked": self.vault_unlocked,
            "denied": denied,
            "count": self.vault.len(),
            "items": items
        });
        if self.popup_kind == "settings" {
            self.post_popup(msg);
        } else {
            self.post(msg);
        }
    }

    unsafe fn dismiss(&mut self) {
        self.close_popup();
        self.vault_unlocked = false;
        self.snap_ts = 0;
        self.panel_pending = false;
        if !self.panel.is_empty() {
            self.panel.clear();
            self.layout();
            self.post(json!({"kind": "dismiss"}));
        }
    }

    unsafe fn open_panel(&mut self, name: &str) {
        self.open_panel_cat(name, -1);
    }

    unsafe fn open_panel_cat(&mut self, name: &str, cat: i64) {
        if name == "settings" && !self.popup.h.is_null() {
            if !self.panel.is_empty() { self.dismiss(); }
            if !self.popup_ready {
                self.pending_settings = Some(cat);
                return;
            }
            if self.open_settings_popup(cat) { return; }
        }
        if matches!(name, "menu" | "save_cred" | "downloads" | "favorites" | "history")
            && self.panel.is_empty()
            && self.open_popup(name)
        {
            return;
        }
        self.close_popup();
        if self.panel == name && cat < 0 {
            self.dismiss();
            return;
        }
        if self.ui.full {
            self.ui.fullscreen(false);
        }
        let mut wait_ready = false;
        if self.panel.is_empty()
            && !self.cur().url.is_empty()
            && self.cur().live
            && IsWindowVisible(self.ui.h) != 0
            && IsIconic(self.ui.h) == 0
        {
            let snap_path = self.root.join("images").join("snap.jpg");
            let left = self.left_w();
            let top = self.top_h();
            let pad = self.page_pad();
            if native::capture_page_jpg(self.ui.h, left, top, pad, &snap_path) {
                self.snap_ts = now_ms() as u64;
                wait_ready = true;
            } else {
                self.snap_ts = 0;
            }
        }
        self.panel = name.into();
        self.panel_pending = wait_ready;
        self.layout();
        let snap = self.snap_ts;
        match name {
            "history" | "favorites" => {
                self.post(json!({
                    "kind": "library",
                    "name": name,
                    "snap": snap,
                    "history": self.p.history,
                    "favorites": self.p.favorites,
                    "closed": !self.closed.is_empty()
                }));
            }
            "notes" => {
                self.post(json!({"kind": "panel", "name": "notes", "snap": snap, "notes": self.p.notes}));
            }
            "downloads" => {
                self.post(json!({"kind": "panel", "name": "downloads", "snap": snap}));
                self.push_downloads();
            }
            "save_cred" => {
                if let Some((site, user, _, upd)) = &self.pending_cred {
                    self.post(json!({
                        "kind": "panel",
                        "name": "save_cred",
                        "snap": snap,
                        "site": site,
                        "username": user,
                        "update": upd
                    }));
                }
            }
            _ => {
                self.post(json!({"kind": "panel", "name": name, "snap": snap, "category": cat}));
            }
        }
    }

    unsafe fn push_downloads(&self) {
        let items: Vec<_> = self
            .downloads
            .iter()
            .map(|d| json!({"id": d.id, "name": d.name, "status": d.status, "pct": d.pct, "path": d.path}))
            .collect();
        if self.popup_kind == "downloads" {
            self.post_popup(json!({"kind": "dl_popup", "items": items}));
        }
        if self.panel == "downloads" {
            self.post(json!({"kind": "downloads", "items": items}));
        }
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
            cef::vesper_cef_focus(0);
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
        let trimmed = input.trim();
        let is_search = cef::resolve(trimmed, self.p.prefs.engine, false).is_none();
        let Some(url) = cef::resolve(trimmed, self.p.prefs.engine, true) else {
            self.notice("Enter an HTTP or HTTPS address or a search term.");
            return;
        };
        if is_search && !trimmed.is_empty() && !self.p.prefs.memory_history && !self.incognito {
            let q: String = trimmed.chars().take(200).collect();
            self.p.searches.retain(|x| !x.eq_ignore_ascii_case(&q));
            self.p.searches.insert(0, q);
            self.p.searches.truncate(100);
        }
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

    unsafe fn login_request(&mut self, i: usize, msg: &str) {
        let tab = &self.tabs[i];
        if self.incognito || i != self.at || !tab.live || tab.loading || tab.cred_nonce == 0
            || !self.panel.is_empty() || !self.popup_kind.is_empty() || self.popup_modal_lock
            || GetForegroundWindow() != self.ui.h { return; }
        let nonce = tab.cred_nonce;
        let Some(data) = msg.strip_prefix(&format!("__VSP_LOGIN_{nonce}:")) else { return };
        let Ok((x,y,top)) = serde_json::from_str::<(i32,i32,i32)>(data) else { return };
        let url = tab.url.clone();
        let id = tab.id;
        let accounts = login_accounts(&self.vault, &url);
        if accounts.is_empty() { return; }
        if !self.popup_ready || self.popup.h.is_null() { return; }
        let dpi = native::dpi(self.ui.h);
        let scale = |v: i32| (v * dpi + 48) / 96;
        let mut rc = RECT::default();
        GetClientRect(self.ui.h, &mut rc);
        let w = scale(264).min(rc.right);
        // Prefer the space below the field. Flip above if that fits more rows.
        let below_y = self.top_h() + scale(y.clamp(0, 32000) + 4);
        let below = (rc.bottom - below_y).max(0);
        let above = (self.top_h() + scale(top.clamp(0, 32000)) - scale(4)).clamp(0, rc.bottom);
        let wanted = scale(8 + 38 * accounts.len() as i32);
        let flip = wanted > below && above > below;
        let available = if flip { above } else { below };
        let rows = ((available * 96 / dpi - 8) / 38).max(1);
        let h = wanted.min(scale(8 + 38 * rows)).min(rc.bottom);
        let mut pt = POINT {
            x: (self.left_w() + self.page_pad() + scale(x.clamp(0, 32000))).clamp(0, rc.right - w),
            y: (if flip { above - h } else { below_y }).clamp(0, rc.bottom - h),
        };
        windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut pt);
        let names: Vec<_> = accounts.iter().map(|(_,name)| name.as_str()).collect();
        self.popup_kind = "login".into();
        self.popup_rect = (pt.x,pt.y,w,h);
        self.popup_anchor_bottom = 0;
        cef::vesper_cef_resize(POPUP_ID, 0, 0, w, h, 1);
        self.sync_popup_theme();
        self.post_popup(json!({"kind":"login_picker","names":names,"nonce":nonce.to_string()}));
        self.login_picker = Some(LoginPicker {tab:id, nonce, url, accounts});
        self.popup.show_at(pt.x,pt.y,w,h);
        cef::vesper_cef_focus(POPUP_ID);
    }

    unsafe fn choose_login(&mut self, token: &str, index: usize) {
        if self.popup_kind != "login" || !self.login_picker.as_ref().is_some_and(|p| p.nonce.to_string() == token) { return; }
        let Some(LoginPicker {tab:id, nonce, url, accounts}) = self.login_picker.take() else { return };
        self.close_popup();
        let current = |app: &Self| app.tabs.get(app.at).is_some_and(|t| t.id == id && t.live && !t.loading && t.url == url && t.cred_nonce == nonce)
            && !app.closing && app.popup_kind.is_empty() && app.panel.is_empty();
        if !current(self) { return; }
        let Some((eid,user)) = accounts.get(index) else { return };
        let Some(e) = self.vault.iter().find(|e| e.id == *eid && &e.username == user) else { return };
        let Some(origin) = login_origin(&e.site,&url) else { return };
        if !self.login_grant.as_ref().is_some_and(|g| g.permits(id, *eid, &origin, Instant::now())) {
            self.login_grant = None;
            self.popup_modal_lock = true;
            let verified = security::verify_windows_hello(self.ui.h);
            self.popup_modal_lock = false;
            if !verified || !current(self) { return; }
            // A failed page-side fill can be retried without another prompt.
            // Reuse never extends the original deadline.
            self.login_grant = Some(LoginGrant {
                tab: id, entry: *eid, origin: origin.clone(), verified: Instant::now(),
            });
        }
        let payload=json!({"username":user,"password":e.password});
        let js=cef::cstr(&format!("{}({},{nonce},{payload});", LOGIN_SCRIPT,json!(origin)));
        cef::vesper_cef_exec_js(id,js.as_ptr());
    }

    unsafe fn inject_cred_watcher(&mut self, i: usize) {
        if self.incognito || !self.tabs[i].live {
            return;
        }
        let Ok(u) = url::Url::parse(&self.tabs[i].url) else { return };
        let Some(host) = u.host_str() else { return };
        if u.scheme() != "https" && !security::is_loopback_host(host) {
            return;
        }
        self.seq += 1;
        let nonce = self.seq ^ (now_ms() as u64) ^ 0x5653_5043;
        self.tabs[i].cred_nonce = nonce;
        let js = format!(
            "(()=>{{if(window.__vspCredN==={nonce})return;window.__vspCredN={nonce};const emit=(root)=>{{const p=(root||document).querySelector('input[type=\"password\"]:not([disabled])');if(!p||!p.value||p.value.length<2)return;const box=p.closest('form')||document;const cands=[...box.querySelectorAll('input:not([disabled]):not([type=\"hidden\"])')];let u='';for(const el of cands){{if(el===p)break;const t=(el.type||'text').toLowerCase();if((t==='email'||t==='text'||t==='tel')&&el.value&&el.value.trim()){{u=el.value.trim()}}}}console.debug('__VSP_CRED_{nonce}:'+JSON.stringify({{u,p:p.value}}));}};document.addEventListener('submit',e=>emit(e.target),true);document.addEventListener('keydown',e=>{{if(e.key==='Enter'&&e.target&&e.target.type==='password')emit(e.target.closest('form')||document)}},true);document.addEventListener('click',e=>{{const b=e.target&&e.target.closest&&e.target.closest('button,input[type=\"submit\"]');if(b)emit(b.closest('form')||document)}},true);let __lastA=-1;const chkA=()=>{{let on=0;for(const m of document.querySelectorAll('video,audio')){{if(!m.paused&&!m.ended&&!m.muted&&m.volume>0){{on=1;break}}}}if(on!==__lastA){{__lastA=on;console.debug('__VSP_AUD_{nonce}:'+on)}}}};for(const ev of ['play','pause','ended','volumechange','emptied'])document.addEventListener(ev,chkA,true);}})();"
        );
        let c = cef::cstr(&js);
        cef::vesper_cef_exec_js(self.tabs[i].id, c.as_ptr());
        if u.scheme() == "https" {
            let code = cef::cstr(&format!("{}({},{nonce});", LOGIN_SCRIPT,json!(u.origin().ascii_serialization())));
            cef::vesper_cef_exec_js(self.tabs[i].id,code.as_ptr());
        }
    }

    unsafe fn handle_cred_capture(&mut self, i: usize, msg: &str) {
        if self.incognito || self.tabs[i].cred_nonce == 0 {
            return;
        }
        let prefix = format!("__VSP_CRED_{}:", self.tabs[i].cred_nonce);
        let Some(payload) = msg.strip_prefix(&prefix) else {
            return;
        };
        let Ok(v) = serde_json::from_str::<Value>(payload) else {
            return;
        };
        let username: String = v["u"].as_str().unwrap_or("").trim().chars().take(256).collect();
        let password: String = v["p"].as_str().unwrap_or("").chars().take(512).collect();
        if password.len() < 2 {
            return;
        }
        let Ok(u) = url::Url::parse(&self.tabs[i].url) else {
            return;
        };
        let Some(site) = login_site(&u) else { return };
        if site.is_empty() {
            return;
        }
        if let Some(existing) = self.vault.iter().find(|e| {
            e.site.eq_ignore_ascii_case(&site)
                && (username.is_empty() || e.username.eq_ignore_ascii_case(&username))
        }) {
            if existing.password == password {
                return; // already saved identically
            }
            self.pending_cred = Some((site, username, password, true));
        } else {
            self.pending_cred = Some((site, username, password, false));
        }
        self.open_panel("save_cred");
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
            native::trace_event(&format!("probe_reject:{payload}"));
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
                cef::vesper_cef_focus(0);
                self.post(json!({"kind": "focus", "field": "address"}));
            }
            "clear_tabs" => {
                let keep_id = self.cur().id;
                for t in &self.tabs {
                    if t.id != keep_id && !t.pinned && t.live {
                        cef::vesper_cef_close_tab(t.id);
                    }
                }
                self.tabs.retain(|t| t.id == keep_id || t.pinned);
                self.at = self.index(keep_id).unwrap_or(0);
                self.changed();
                self.show();
            }
            "escape" => {
                if !self.popup_kind.is_empty() || !self.panel.is_empty() {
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
            "find" => {
                if !self.cur().url.is_empty() && self.cur().live {
                    self.dismiss();
                    self.find_open = true;
                    self.layout();
                    self.refresh();
                    self.post(json!({"kind": "find_open"}));
                }
            }
            "incognito" => {
                if let Ok(exe) = env::current_exe() {
                    let _ = std::process::Command::new(exe).arg("--incognito").spawn();
                }
            }
            "settings" | "notes" | "links" | "engine" | "history" | "favorites" | "downloads" | "tabs_search" => {
                self.open_panel(k);
            }
            "bookmarks_bar" => {
                self.p.prefs.bookmarks_bar = !self.p.prefs.bookmarks_bar;
                self.changed();
                self.layout();
                self.refresh();
            }
            "sidebar_compact" => {
                if self.p.prefs.sidebar {
                    self.p.prefs.sidebar_compact = !self.p.prefs.sidebar_compact;
                    self.changed();
                    self.layout();
                    self.refresh();
                }
            }
            "default_browser" => {
                native::register_default_browser();
            }
            "update_install" => {
                self.dismiss();
                let ver = self.update_ver.clone();
                if !ver.is_empty() {
                    std::thread::spawn(move || {
                        if let Some(path) = download_installer_to_temp(&ver) {
                            send(Event::UpdateDownloaded(path));
                        } else {
                            send(Event::OpenUrl(
                                "https://github.com/e3x4i/Vesper/releases/latest".into(),
                            ));
                        }
                    });
                }
            }
            "pick" => {
                self.popup_modal_lock = true;
                let picked = native::pick_image(self.ui.h);
                self.popup_modal_lock = false;
                if let Some(src) = picked {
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
                                if self.popup_kind == "settings" {
                                    self.post_popup(json!({"kind": "custom"}));
                                } else {
                                    self.post(json!({"kind": "custom"}));
                                }
                            }
                        }
                    }
                }
                if self.popup_kind == "settings" {
                    cef::vesper_cef_focus(POPUP_ID);
                }
            }
            "clear" => {
                self.p.history.clear();
                self.closed.clear();
                self.changed();
                if self.popup_kind == "history" {
                    self.post_popup(json!({"kind": "lib_popup", "name": "history", "items": self.p.history, "animate": false}));
                } else {
                    self.open_panel("history");
                }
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
            "login_pick" => self.choose_login(s, id as usize),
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
                        "menu" => {
                            let cx = v["x"].as_f64().unwrap_or(120.0);
                            let cy = v["y"].as_f64().unwrap_or(120.0);
                            self.open_tab_menu(i, cx, cy);
                        }
                        _ => {}
                    }
                }
            }
            "exception" => {
                let Some(domain) = saver::host(s) else {
                    if self.popup_kind == "settings" {
                        self.post_popup(json!({"kind": "badSite"}));
                    } else {
                        self.post(json!({"kind": "badSite"}));
                    }
                    return;
                };
                let list = &mut self.p.prefs.exceptions;
                if v["remove"] == true {
                    list.retain(|x| x != &domain);
                } else if !list.contains(&domain) {
                    if list.len() >= 100 {
                        if self.popup_kind == "settings" {
                            self.post_popup(json!({"kind": "badSite"}));
                        } else {
                            self.post(json!({"kind": "badSite"}));
                        }
                        return;
                    }
                    list.push(domain);
                    list.sort();
                }
                self.changed();
                self.refresh();
                if self.popup_kind == "settings" {
                    self.post_popup(json!({"kind": "exceptions"}));
                } else {
                    self.post(json!({"kind": "exceptions"}));
                }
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
                        self.p.searches.clear();
                        self.closed.clear();
                    }
                    security::sync_flags(&o);
                    let layout_changed = o.bookmarks_bar != self.p.prefs.bookmarks_bar
                        || o.sidebar != self.p.prefs.sidebar
                        || o.sidebar_compact != self.p.prefs.sidebar_compact;
                    self.p.prefs = o;
                    self.changed();
                    if layout_changed {
                        self.layout();
                    }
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
                self.popup_modal_lock = true;
                let ok = self.vault_unlocked || security::verify_windows_hello(self.ui.h);
                self.popup_modal_lock = false;
                if ok {
                    self.vault_unlocked = true;
                    self.send_vault(false);
                } else {
                    self.send_vault(true);
                }
                if self.popup_kind == "settings" {
                    cef::vesper_cef_focus(POPUP_ID);
                }
            }
            "vault_lock" => {
                self.login_grant = None;
                self.vault_unlocked = false;
                self.send_vault(false);
            }
            "vault_secret" => {
                if !self.vault_unlocked || (self.popup_kind != "settings" && self.panel != "settings") || !matches!(s, "show" | "edit" | "copy") { return; }
                if let Some(entry) = self.vault.iter().find(|e| e.id == id) {
                    if s == "copy" {
                        let ok = native::copy_to_clipboard(self.ui.h, &entry.password);
                        let response = json!({"kind":"vault_copy","id":id,"ok":ok,"seq":v["seq"]});
                        if self.popup_kind == "settings" { self.post_popup(response); }
                        else if self.panel == "settings" { self.post(response); }
                        return;
                    }
                    let msg = json!({"kind":"vault_secret","id":id,"value":entry.password,"action":s,"seq":v["seq"]});
                    if self.popup_kind == "settings" { self.post_popup(msg); }
                    else if self.panel == "settings" { self.post(msg); }
                }
            }
            "vault_save" => {
                if !self.vault_unlocked {
                    self.send_vault(true);
                    return;
                }
                let site: String = v["site"].as_str().unwrap_or("").trim().chars().take(256).collect();
                let username: String = v["username"].as_str().unwrap_or("").trim().chars().take(256).collect();
                let password: String = v["password"].as_str().unwrap_or("").chars().take(512).collect();
                if saver::host(&site).is_none() || password.is_empty() {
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
                self.login_grant = None;
                let _ = profile::save_vault(&self.root, &self.vault);
                self.send_vault(false);
            }
            "vault_delete" => {
                if !self.vault_unlocked {
                    self.send_vault(true);
                    return;
                }
                self.vault.retain(|e| e.id != id);
                self.login_grant = None;
                let _ = profile::save_vault(&self.root, &self.vault);
                self.send_vault(false);
            }
            "vault_import_csv" => {
                if !self.vault_unlocked {
                    self.send_vault(true);
                    return;
                }
                let mut added = 0usize;
                self.popup_modal_lock = true;
                let picked_csv = native::pick_csv(self.ui.h);
                self.popup_modal_lock = false;
                if let Some(path) = picked_csv {
                    if let Ok(raw) = fs::read_to_string(&path) {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        let mut lines = raw.lines();
                        let header = lines.next().unwrap_or("").to_ascii_lowercase();
                        let cols: Vec<&str> = header.split(',').map(|c| c.trim().trim_matches('"')).collect();
                        let url_i = cols.iter().position(|&c| c == "url" || c == "origin" || c == "website").unwrap_or(1);
                        let user_i = cols.iter().position(|&c| c == "username" || c == "login" || c == "email").unwrap_or(2);
                        let pass_i = cols.iter().position(|&c| c == "password").unwrap_or(3);
                        for line in lines {
                            if self.vault.len() >= 500 {
                                break;
                            }
                            let mut fields = Vec::new();
                            let mut cur = String::new();
                            let mut in_q = false;
                            let mut chars = line.chars().peekable();
                            while let Some(ch) = chars.next() {
                                if ch == '"' {
                                    if in_q && chars.peek() == Some(&'"') {
                                        cur.push('"');
                                        chars.next();
                                    } else {
                                        in_q = !in_q;
                                    }
                                } else if ch == ',' && !in_q {
                                    fields.push(std::mem::take(&mut cur));
                                } else {
                                    cur.push(ch);
                                }
                            }
                            fields.push(cur);
                            let raw_u = fields.get(url_i).map(|s| s.trim()).unwrap_or("");
                            let user: String = fields.get(user_i).map(|s| s.trim()).unwrap_or("").chars().take(256).collect();
                            let pass: String = fields.get(pass_i).map(|s| s.as_str()).unwrap_or("").chars().take(512).collect();
                            if raw_u.is_empty() || pass.is_empty() {
                                continue;
                            }
                            let site = url::Url::parse(raw_u)
                                .ok()
                                .and_then(|u| login_site(&u))
                                .unwrap_or_else(|| raw_u.chars().take(256).collect());
                            if saver::host(&site).is_none() {
                                continue;
                            }
                            if !self.vault.iter().any(|e| e.site.eq_ignore_ascii_case(&site) && e.username.eq_ignore_ascii_case(&user)) {
                                let next_id = self.vault.iter().map(|e| e.id).max().unwrap_or(0) + 1;
                                self.vault.push(profile::VaultEntry { id: next_id, site, username: user, password: pass, updated: now });
                                added += 1;
                            }
                        }
                        if added > 0 {
                            self.login_grant = None;
                            let _ = profile::save_vault(&self.root, &self.vault);
                        }
                    }
                }
                self.send_vault(false);
                if self.popup_kind == "settings" {
                    self.post_popup(json!({"kind": "vault_imported", "count": added}));
                    cef::vesper_cef_focus(POPUP_ID);
                } else {
                    self.post(json!({"kind": "vault_imported", "count": added}));
                }
            }
            "vault_fill" => {
                if !self.vault_unlocked || self.cur().url.is_empty() || !self.cur().live {
                    return;
                }
                if let Some(entry) = self.vault.iter().find(|e| e.id == id).cloned() {
                    let Some(page) = fill_origin(&entry.site, &self.cur().url) else { return };
                    let origin = serde_json::to_string(&page).unwrap();
                    let u_json = serde_json::to_string(&entry.username).unwrap_or_else(|_| "\"\"".into());
                    let p_json = serde_json::to_string(&entry.password).unwrap_or_else(|_| "\"\"".into());
                    let js = format!(
                        "(()=>{{if(location.origin!=={origin})return;const set=(el,val)=>{{if(!el)return;const d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');d&&d.set?d.set.call(el,val):(el.value=val);el.dispatchEvent(new Event('input',{{bubbles:true}}));el.dispatchEvent(new Event('change',{{bubbles:true}}));}};const p=document.querySelector('input[type=\"password\"]:not([disabled])');if(p){{set(p,{p_json});const form=p.closest('form')||document;const u=form.querySelector('input[type=\"email\"],input[type=\"text\"],input[name*=\"user\" i],input[name*=\"login\" i],input[autocomplete=\"username\"]');if(u&&u!==p)set(u,{u_json});}}}})();"
                    );
                    let c = cef::cstr(&js);
                    cef::vesper_cef_exec_js(self.cur().id, c.as_ptr());
                    self.dismiss();
                }
            }
            "cred_save" => {
                if let Some((site, orig_user, password, _)) = self.pending_cred.take() {
                    let custom_user: String = v["username"]
                        .as_str()
                        .unwrap_or(&orig_user)
                        .trim()
                        .chars()
                        .take(256)
                        .collect();
                    let username = if custom_user.is_empty() { orig_user } else { custom_user };
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    if let Some(existing) = self.vault.iter_mut().find(|e| {
                        e.site.eq_ignore_ascii_case(&site)
                            && (username.is_empty() || e.username.eq_ignore_ascii_case(&username))
                    }) {
                        if !username.is_empty() {
                            existing.username = username;
                        }
                        existing.password = password;
                        existing.updated = now;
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
                    self.login_grant = None;
                    let _ = profile::save_vault(&self.root, &self.vault);
                    if self.vault_unlocked {
                        self.send_vault(false);
                    }
                    self.dismiss();
                }
            }
            "cred_dismiss" => {
                self.pending_cred = None;
                self.dismiss();
            }
            "panel_ready" => {
                if self.panel_pending {
                    self.panel_pending = false;
                    self.layout();
                }
            }
            "popup_height" => {
                if !self.popup_kind.is_empty() {
                    let css_h = v["id"].as_i64().unwrap_or(0) as i32;
                    if css_h >= 120 && css_h <= 700 {
                        let d = native::dpi(self.ui.h);
                        let ph = (css_h * d + 48) / 96;
                        let (px, mut py, pw, _) = self.popup_rect;
                        if self.popup_anchor_bottom > 0 {
                            py = self.popup_anchor_bottom - ph;
                        }
                        self.popup_rect = (px, py, pw, ph);
                        cef::vesper_cef_resize(POPUP_ID, 0, 0, pw, ph, 1);
                        self.popup.resize_at(px, py, pw, ph);
                    }
                }
            }
            "downloads" | "favorites" | "history" => {
                let anchor = match (v["ax"].as_f64(), v["ay"].as_f64(), v["aw"].as_f64(), v["ah"].as_f64()) {
                    (Some(ax), Some(ay), Some(aw), Some(ah)) => Some((ax, ay, aw, ah)),
                    _ => None,
                };
                if !self.panel.is_empty() || !self.open_anchored_popup(action, anchor) {
                    self.open_panel(action);
                }
            }
            "remove_lib" => {
                let kind = v["kind"].as_str().unwrap_or("");
                if kind == "favorites" {
                    self.p.favorites.retain(|l| l.url != s);
                } else {
                    self.p.history.retain(|l| l.url != s);
                }
                self.changed();
                self.refresh();
                if self.popup_kind == kind {
                    let list = if kind == "favorites" { &self.p.favorites } else { &self.p.history };
                    self.post_popup(json!({"kind": "lib_popup", "name": kind, "items": list, "animate": false}));
                }
            }
            "settings" => {
                let cat = v["id"].as_i64().unwrap_or(-1);
                self.open_panel_cat("settings", cat);
            }
            "omni_show" => {
                if !self.popup_ready || self.popup.h.is_null() || !self.panel.is_empty() {
                    return;
                }
                let x = v["x"].as_f64().unwrap_or(0.0);
                let y = v["y"].as_f64().unwrap_or(80.0);
                let w = v["w"].as_f64().unwrap_or(480.0);
                let h = v["h"].as_f64().unwrap_or(200.0);
                let d = native::dpi(self.ui.h) as f64 / 96.0;
                let mut pt = POINT { x: 0, y: 0 };
                windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut pt);
                let px = pt.x + (x * d).round() as i32;
                let py = pt.y + (y * d).round() as i32;
                let pw = (w * d).round().max(200.0) as i32;
                let ph = (h * d).round().clamp(44.0, 460.0) as i32;
                self.leave_settings();
                self.popup_kind = "omnibox".into();
                self.popup_rect = (px, py, pw, ph);
                self.sync_popup_theme();
                self.post_popup(json!({
                    "kind": "omni_render",
                    "items": v["items"],
                    "active": v["active"],
                    "query": v["query"]
                }));
                cef::vesper_cef_resize(POPUP_ID, 0, 0, pw, ph, 1);
                self.popup.show_noactivate(px, py, pw, ph);
            }
            "omni_hide" => {
                if self.popup_kind == "omnibox" {
                    self.close_popup();
                }
            }
            "omni_pick" => {
                self.close_popup();
                if !s.is_empty() {
                    self.navigate(s);
                }
            }
            "essential" => {
                if v["remove"] == true {
                    self.p.essentials.retain(|e| e.url != s);
                } else if cef::is_site(s) {
                    if self.p.essentials.iter().any(|e| e.url == s) {
                        self.p.essentials.retain(|e| e.url != s);
                    } else if self.p.essentials.len() < 12 {
                        let title = v["title"].as_str().unwrap_or("").trim();
                        let t = if title.is_empty() {
                            url::Url::parse(s)
                                .ok()
                                .and_then(|u| u.host_str().map(str::to_owned))
                                .unwrap_or_else(|| s.into())
                        } else {
                            title.chars().take(40).collect()
                        };
                        self.p.essentials.push(Link::new(&t, s));
                    }
                }
                self.changed();
                self.dismiss();
                self.refresh();
            }
            "omni_del_search" => {
                if !s.is_empty() {
                    self.p.searches.retain(|x| !x.eq_ignore_ascii_case(s));
                    self.changed();
                    self.refresh();
                }
            }
            "clear_data" => {
                if v["history"] == true {
                    self.p.history.clear();
                    self.p.searches.clear();
                    self.closed.clear();
                    self.changed();
                }
                if v["cookies"] == true {
                    cef::vesper_cef_clear_cookies();
                }
                if v["cache"] == true {
                    let cache_dir = self.root.join("CefCache");
                    for sub in ["Cache", "Code Cache", "GPUCache"] {
                        let _ = fs::remove_dir_all(cache_dir.join(sub));
                    }
                }
                self.refresh();
                if self.popup_kind == "settings" {
                    self.post_popup(json!({"kind": "data_cleared"}));
                } else {
                    self.post(json!({"kind": "data_cleared"}));
                }
            }
            "find" => {
                if self.cur().live && !self.cur().url.is_empty() {
                    let fwd = if v["back"] == true { 0 } else { 1 };
                    let next = if v["next"] == true { 1 } else { 0 };
                    if s.is_empty() {
                        cef::vesper_cef_stop_find(self.cur().id);
                        self.post(json!({"kind": "find_res", "active": 0, "count": 0}));
                    } else {
                        let c = cef::cstr(s);
                        cef::vesper_cef_find(self.cur().id, c.as_ptr(), fwd, next);
                    }
                }
            }
            "find_close" => {
                if self.find_open {
                    self.find_open = false;
                    if self.cur().live {
                        cef::vesper_cef_stop_find(self.cur().id);
                    }
                    self.layout();
                    self.refresh();
                }
            }
            "dl_open" => {
                if !s.is_empty() && self.downloads.iter().any(|d| d.path == s) {
                    if let Ok(profile_dir) = env::var("USERPROFILE") {
                        let dl_root = PathBuf::from(profile_dir).join("Downloads");
                        if let (Ok(canon_root), Ok(canon_target)) =
                            (fs::canonicalize(&dl_root), fs::canonicalize(s))
                        {
                            if canon_target.starts_with(&canon_root) && canon_target.is_file() {
                                let _ = std::process::Command::new("explorer.exe")
                                    .arg(&canon_target)
                                    .spawn();
                            }
                        }
                    }
                }
            }
            "dl_folder" => {
                if !s.is_empty() && self.downloads.iter().any(|d| d.path == s) {
                    if let Ok(profile_dir) = env::var("USERPROFILE") {
                        let dl_root = PathBuf::from(profile_dir).join("Downloads");
                        if let (Ok(canon_root), Ok(canon_target)) =
                            (fs::canonicalize(&dl_root), fs::canonicalize(s))
                        {
                            if canon_target.starts_with(&canon_root) {
                                let _ = std::process::Command::new("explorer.exe")
                                    .arg(format!("/select,{}", canon_target.display()))
                                    .spawn();
                            }
                        }
                    }
                }
            }
            "dl_clear" => {
                self.downloads.retain(|d| d.status == "Downloading" || d.status == "Paused");
                self.refresh();
                self.push_downloads();
            }
            "dl_pause" => {
                let dl_id = id as u32;
                cef::vesper_cef_download_cmd(dl_id, 1);
                if let Some(d) = self.downloads.iter_mut().find(|d| d.id == dl_id) {
                    d.status = "Paused".into();
                }
                self.refresh();
                self.push_downloads();
            }
            "dl_resume" => {
                let dl_id = id as u32;
                cef::vesper_cef_download_cmd(dl_id, 2);
                if let Some(d) = self.downloads.iter_mut().find(|d| d.id == dl_id) {
                    d.status = "Downloading".into();
                }
                self.refresh();
                self.push_downloads();
            }
            "dl_cancel" => {
                let dl_id = id as u32;
                cef::vesper_cef_download_cmd(dl_id, 0);
                if let Some(d) = self.downloads.iter_mut().find(|d| d.id == dl_id) {
                    d.status = "Canceled".into();
                }
                self.refresh();
                self.push_downloads();
            }
            "dl_delete" => {
                let dl_id = id as u32;
                let path = if !s.is_empty() {
                    s.to_string()
                } else {
                    self.downloads
                        .iter()
                        .find(|d| d.id == dl_id)
                        .map(|d| d.path.clone())
                        .unwrap_or_default()
                };
                if !path.is_empty() && self.downloads.iter().any(|d| d.path == path && d.id == dl_id) {
                    if let Ok(profile_dir) = env::var("USERPROFILE") {
                        let dl_root = PathBuf::from(profile_dir).join("Downloads");
                        let target = PathBuf::from(&path);
                        if let (Ok(canon_root), Ok(canon_target)) =
                            (fs::canonicalize(&dl_root), fs::canonicalize(&target))
                        {
                            if canon_target.starts_with(&canon_root) && canon_target.is_file() {
                                let _ = fs::remove_file(&canon_target);
                            }
                        }
                    }
                }
                self.downloads.retain(|d| {
                    if dl_id != 0 {
                        d.id != dl_id
                    } else {
                        d.path != path
                    }
                });
                self.refresh();
                self.push_downloads();
            }
            "reorder" => {
                let Some(to) = v["target"].as_u64().and_then(|target| self.index(target)) else { return };
                if let Some(from) = self.index(id) {
                    if from != to && self.tabs[from].pinned == self.tabs[to].pinned {
                        let active_id = self.tabs[self.at].id;
                        let item = self.tabs.remove(from);
                        self.tabs.insert(to, item);
                        if let Some(new_at) = self.index(active_id) {
                            self.at = new_at;
                        }
                        self.changed();
                        self.refresh();
                    }
                }
            }
            "import_bookmarks" => {
                let imported = read_chromium_bookmarks();
                let mut added = 0usize;
                for link in imported {
                    if self.p.favorites.len() >= 500 {
                        break;
                    }
                    if !self.p.favorites.iter().any(|x| x.url == link.url) {
                        self.p.favorites.push(link);
                        added += 1;
                    }
                }
                if added > 0 {
                    self.changed();
                    self.refresh();
                }
                if self.popup_kind == "favorites" {
                    self.post_popup(json!({"kind": "lib_popup", "name": "favorites", "items": self.p.favorites, "animate": false}));
                    self.post_popup(json!({"kind": "imported", "count": added}));
                } else if self.panel == "favorites" {
                    self.post(json!({
                        "kind": "library",
                        "name": "favorites",
                        "history": self.p.history,
                        "favorites": self.p.favorites,
                        "closed": !self.closed.is_empty()
                    }));
                }
                if self.popup_kind == "settings" {
                    self.post_popup(json!({"kind": "imported", "count": added}));
                } else {
                    self.post(json!({"kind": "imported", "count": added}));
                }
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
                self.close_popup();
                self.layout();
                self.refresh();
            }
            Event::PopupBlur => {
                if !self.popup_modal_lock {
                    self.close_popup();
                }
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
            Event::UpdateReady(ver) => {
                self.update_ver = ver;
                self.refresh();
            }
            Event::UpdateDownloaded(path) => {
                if std::process::Command::new(&path).spawn().is_ok() {
                    self.begin_quit();
                } else {
                    self.add(Link::new("", "https://github.com/e3x4i/Vesper/releases/latest"));
                }
            }
            Event::OpenUrl(url) => {
                if cef::is_site(&url) {
                    self.restore_from_tray();
                    self.add(Link::new("", &url));
                }
            }
            Event::Command(c) => self.command(c),
            Event::Cef(tab_id, kind, text) => {
                if kind != 10 {
                    native::trace_event(&format!("cef:tab={tab_id},k={kind}"));
                } else if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if let Some(a) = v["action"].as_str() {
                        native::trace_event(&format!("ui:{a}"));
                    }
                    self.handle_ui_msg(v);
                    return;
                }
                if kind == 10 {
                    return;
                }
                // Creation is asynchronous. Close orphaned browsers on the event queue,
                // after CEF finishes on_after_created, never inside that callback.
                if kind == 1 && (self.closing ||
                    (tab_id != 0 && tab_id != POPUP_ID && self.index(tab_id).is_none())) {
                    cef::vesper_cef_close_tab(tab_id);
                    return;
                }
                if tab_id == POPUP_ID {
                    if kind == 5 && text.starts_with("0,") && !self.popup_ready {
                        self.popup_ready = true;
                        self.sync_popup_theme();
                        cef::vesper_cef_resize(POPUP_ID, 0, 0, 1, 1, 0);
                        if let Some(cat) = self.pending_settings.take() {
                            self.open_settings_popup(cat);
                        }
                    } else if kind == 2 && self.closing && cef::vesper_cef_open_count() == 0 {
                        cef::vesper_cef_quit_loop();
                    }
                    return;
                }
                if tab_id == 0 {
                    if kind == 1 {
                        self.layout();
                    } else if kind == 5 && text.starts_with("0,") && !self.shell_ready {
                        self.shell_ready = true;
                        if !self.cur().url.is_empty() && !self.cur().live {
                            self.ensure_live(self.at);
                        }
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
                    let parts: Vec<&str> = text.splitn(5, '|').collect();
                    if parts.len() >= 4 {
                        let dl_id: u32 = parts[0].parse().unwrap_or(0);
                        let name = parts[1].to_string();
                        let status = parts[2].to_string();
                        let pct = parts[3].parse().unwrap_or(0);
                        let path = parts.get(4).copied().unwrap_or("").to_string();
                        let mut is_new = false;
                        if let Some(pos) = self.downloads.iter().position(|d| {
                            (dl_id != 0 && d.id == dl_id)
                                || (!path.is_empty() && d.path == path)
                        }) {
                            self.downloads[pos].name = name;
                            self.downloads[pos].status = status;
                            self.downloads[pos].pct = pct;
                            if !path.is_empty() {
                                self.downloads[pos].path = path;
                            }
                        } else {
                            is_new = true;
                            self.downloads.push_front(DownloadRec {
                                id: dl_id,
                                name,
                                status,
                                pct,
                                path,
                            });
                            self.downloads.truncate(30);
                        }
                        self.refresh();
                        if is_new {
                            if self.p.prefs.motion && self.p.prefs.transitions {
                                let mut cur_pt = POINT { x: 0, y: 0 };
                                windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut cur_pt);
                                let mut rc = RECT::default();
                                GetClientRect(self.ui.h, &mut rc);
                                let mut wpt = POINT { x: 0, y: 0 };
                                windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.ui.h, &mut wpt);
                                let d = native::dpi(self.ui.h);
                                let (ex, ey) = if self.p.prefs.sidebar {
                                    let lw = self.left_w();
                                    let rx = if self.p.prefs.sidebar_compact { lw / 2 } else { (lw * 38) / 100 };
                                    (wpt.x + rx, wpt.y + rc.bottom - (26 * d + 48) / 96)
                                } else {
                                    (wpt.x + rc.right - (124 * d + 48) / 96, wpt.y + (59 * d + 48) / 96)
                                };
                                native::fly_download_icon(cur_pt.x, cur_pt.y, ex, ey, &self.p.prefs.accent);
                            }
                            if self.panel.is_empty() && self.popup_kind.is_empty() {
                                self.open_anchored_popup("downloads", None);
                            } else {
                                self.push_downloads();
                            }
                        } else {
                            self.push_downloads();
                        }
                    }
                    return;
                }
                if kind == 15 {
                    if tab_id == self.cur().id {
                        let fs = text == "1";
                        self.ui.fullscreen(fs);
                        self.layout();
                        self.refresh();
                    }
                    return;
                }
                if kind == 13 {
                    if let Some((a, c)) = text.split_once('|') {
                        let active: i32 = a.parse().unwrap_or(0);
                        let count: i32 = c.parse().unwrap_or(0);
                        self.post(json!({"kind": "find_res", "active": active, "count": count}));
                    }
                    return;
                }
                if kind == 14 {
                    if let Some((op, val)) = text.split_once('|') {
                        match op {
                            "tab" if cef::is_site(val) => self.add(Link::new("", val)),
                            "incog" if cef::is_site(val) => {
                                if let Ok(exe) = env::current_exe() {
                                    let _ = std::process::Command::new(exe)
                                        .args(["--incognito", val])
                                        .spawn();
                                }
                            }
                            "copy" => { native::copy_to_clipboard(self.ui.h, val); },
                            "search" => {
                                if let Some(u) = cef::resolve(val, self.p.prefs.engine, true) {
                                    self.add(Link::new("", &u));
                                }
                            }
                            _ => {}
                        }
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
                                if self.login_grant.as_ref().is_some_and(|g| g.tab == tab_id &&
                                    url::Url::parse(&text).map_or(true, |u| u.origin().ascii_serialization() != g.origin)) {
                                    self.login_grant = None;
                                }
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
                                    self.inject_cred_watcher(i);
                                    if self.popup_kind == "settings" && self.at == i {
                                        self.settings_blur(true);
                                    }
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
                        12 => {
                            if text.starts_with("__VSP_LOGIN_") {
                                self.login_request(i,&text);
                            } else if text.starts_with("__VSP_AUD_") {
                                let pfx = format!("__VSP_AUD_{}:", self.tabs[i].cred_nonce);
                                if let Some(v) = text.strip_prefix(&pfx) {
                                    let on = v == "1";
                                    if self.tabs[i].audible != on {
                                        self.tabs[i].audible = on;
                                        self.refresh();
                                    }
                                }
                            } else if text.starts_with("__VSP_CRED_") {
                                self.handle_cred_capture(i, &text);
                            } else {
                                self.finish_probe(tab_id, &text);
                            }
                        }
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
        if !pump_until(15, || cef::vesper_cef_open_count() <= 2) {
            return Err(format!("tab cleanup timeout: {} CEF instances", cef::vesper_cef_open_count()));
        }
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
        let incognito = env::args().any(|a| a == "--incognito");
        let startup_url = env::args()
            .skip(1)
            .find(|a| !a.starts_with('-') && cef::is_site(a));

        if !bench && !incognito {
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
                    if let Some(ref u) = startup_url {
                        native::send_url_to_existing(h, u);
                    }
                }
                return 0;
            }
        }

        let base = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let normal_root = base.join("VesperCef050");
        let root = if bench {
            base.join("VesperBench")
                .join("RustCef050")
                .join(format!("{}-{}", std::process::id(), now_ms()))
        } else if incognito {
            env::temp_dir().join(format!("VesperIncognito-{}-{}", std::process::id(), now_ms()))
        } else {
            normal_root.clone()
        };
        if fs::create_dir_all(root.join("images")).is_err() {
            return 1;
        }
        native::install_crash_logger(root.join("crash_trace.txt"));
        let mut p = if incognito {
            let mut inc = Profile::default();
            if let Ok(base_p) = Profile::load(&normal_root) {
                inc.prefs.theme = base_p.prefs.theme;
                inc.prefs.accent = base_p.prefs.accent;
                inc.prefs.icon_pack = base_p.prefs.icon_pack;
                inc.prefs.search_pos = base_p.prefs.search_pos;
                inc.prefs.clock_pos = base_p.prefs.clock_pos;
                inc.prefs.adblock = base_p.prefs.adblock;
                inc.prefs.trackers = base_p.prefs.trackers;
                inc.prefs.https_only = base_p.prefs.https_only;
            }
            inc.prefs.memory_history = true;
            inc.prefs.restore = false;
            inc.prefs.tray = false;
            inc
        } else {
            match Profile::load(&root) {
                Ok(prof) => prof,
                Err(_) => {
                    MessageBoxW(null_mut(), w!("Cannot read the profile."), w!("Vesper"), MB_OK);
                    return 1;
                }
            }
        };
        p.prefs.sanitize();
        security::sync_flags(&p.prefs);
        if !bench && !incognito && p.prefs.hello_lock && !security::verify_windows_hello(null_mut()) {
            return 0;
        }

        // Register embedded UI HTML/CSS/JS and image directories for https://vesper.internal/*
        let html = include_str!("../ui/index.html")
            .replace("/*STYLE*/", include_str!("../ui/style.css"))
            .replace("{{VERSION}}", env!("CARGO_PKG_VERSION"));
        let script = include_bytes!("../ui/view.js");
        let builtin_dir = env::current_exe()
            .unwrap_or_default()
            .with_file_name("images");
        let local_dir = root.join("images");
        let c_builtin = cef::cstr(&builtin_dir.to_string_lossy());
        let c_local = cef::cstr(&local_dir.to_string_lossy());
        cef::vesper_cef_set_shell_assets(
            html.as_ptr() as *const c_char,
            html.len(),
            script.as_ptr() as *const c_char,
            script.len(),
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
        let mut at = p.selected.min(tabs.len() - 1);
        let mut seq = tabs.len() as u64;
        if let Some(u) = startup_url {
            seq += 1;
            if tabs.len() == 1 && tabs[0].url.is_empty() {
                tabs[0] = Tab::new(seq, Link::new("", &u));
                at = 0;
            } else {
                tabs.push(Tab::new(seq, Link::new("", &u)));
                at = tabs.len() - 1;
            }
        }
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

        let popup = if bench {
            native::PopupWin { h: null_mut() }
        } else {
            let pw = native::PopupWin::new(ui.h);
            if !pw.h.is_null() {
                let c_pop = cef::cstr(POPUP_URL);
                cef::vesper_cef_create_tab(
                    POPUP_ID,
                    1,
                    pw.h as *mut c_void,
                    0,
                    0,
                    332,
                    520,
                    c_pop.as_ptr(),
                );
            }
            pw
        };

        let vault = if incognito { Vec::new() } else { profile::load_vault(&root) };
        let app = App {
            ui,
            popup,
            popup_ready: false,
            popup_kind: String::new(),
            pending_settings: None,
            blurred_tab: None,
            popup_rect: (0, 0, 332, 520),
            popup_anchor_bottom: 0,
            popup_modal_lock: false,
            popup_closed_at: None,
            root: root.clone(),
            p,
            vault,
            login_picker: None,
            login_grant: None,
            vault_unlocked: false,
            writer: if incognito { None } else { writer },
            tabs,
            closed: VecDeque::new(),
            downloads: VecDeque::new(),
            at,
            seq,
            panel: String::new(),
            panel_pending: false,
            snap_ts: 0,
            find_open: false,
            pending_cred: None,
            incognito,
            update_ver: String::new(),
            shell_ready: false,
            dirty: false,
            closing: false,
        };
        if !bench && !incognito {
            std::thread::spawn(|| {
                if let Some(ver) = check_latest_release() {
                    send(Event::UpdateReady(ver));
                }
            });
        }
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
        if bench || incognito {
            let _ = fs::remove_dir_all(&root);
        }
        code
    }
}
