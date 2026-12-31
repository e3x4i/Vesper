use crate::{cef, saver, security};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::mpsc, thread};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{PostMessageW, WM_APP},
};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Link {
    #[serde(default)]
    pub pinned: bool,
    pub title: String,
    pub url: String,
}
impl Link {
    pub fn new(title: &str, url: &str) -> Self {
        Self {
            title: title.into(),
            pinned: false,
            url: url.into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct VaultEntry {
    pub id: u64,
    pub site: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub updated: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub theme: u8,
    pub icon_pack: u8,
    pub accent: String,
    pub wallpaper: u8,
    pub search_pos: u8,
    pub clock_pos: u8,
    pub custom: String,
    pub engine: u8,
    pub clock: bool,
    pub bookmarks_bar: bool,
    pub sidebar: bool,
    pub sidebar_compact: bool,
    pub floating_search: bool,
    pub motion: bool,
    pub character: bool,
    pub weather: bool,
    pub transitions: bool,
    pub restore: bool,
    pub preload: bool,
    pub sleep: u32,
    pub saver: saver::Mode,
    pub exceptions: Vec<String>,
    pub rings: bool,
    pub tray: bool,
    pub encrypt_profile: bool,
    pub memory_history: bool,
    pub hello_lock: bool,
    pub https_only: bool,
    pub adblock: bool,
    pub trackers: bool,
    pub tracking_level: u8,
    pub safe_downloads: bool,
    pub block_camera: bool,
    pub block_mic: bool,
    pub block_geo: bool,
    pub block_notify: bool,
    pub hotkeys: std::collections::BTreeMap<String, String>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            theme: 0,
            icon_pack: 1,
            accent: "#C0CCDE".into(),
            wallpaper: 0,
            search_pos: 2,
            clock_pos: 2,
            custom: String::new(),
            engine: 0,
            clock: true,
            bookmarks_bar: false,
            sidebar: true,
            sidebar_compact: false,
            floating_search: true,
            motion: true,
            character: true,
            weather: true,
            transitions: true,
            restore: true,
            preload: true,
            sleep: 5,
            saver: saver::Mode::Balanced,
            exceptions: vec![],
            rings: true,
            tray: true,
            encrypt_profile: true,
            memory_history: false,
            hello_lock: false,
            https_only: true,
            adblock: true,
            trackers: true,
            tracking_level: 1,
            safe_downloads: true,
            block_camera: false,
            block_mic: false,
            block_geo: false,
            block_notify: false,
            hotkeys: std::collections::BTreeMap::new(),
        }
    }
}
impl Options {
    pub fn sanitize(&mut self) {
        self.exceptions = self
            .exceptions
            .iter()
            .filter_map(|s| saver::host(s))
            .take(100)
            .collect();
        self.exceptions.sort();
        self.exceptions.dedup();
        if self.theme > 3 {
            self.theme = 0;
        }
        if self.search_pos > 2 {
            self.search_pos = 2;
        }
        if self.clock_pos > 2 {
            self.clock_pos = 2;
        }
        if self.icon_pack > 2 {
            self.icon_pack = 1;
        }
        if self.engine > 2 {
            self.engine = 0;
        }
        if self.tracking_level > 2 {
            self.tracking_level = 1;
        }
        if !matches!(self.sleep, 0 | 1 | 5 | 15) {
            self.sleep = 5;
        }
        if !matches!(self.custom.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp") {
            self.custom.clear();
        }
        if self.wallpaper > 4 || self.wallpaper == 4 && self.custom.is_empty() {
            self.wallpaper = 0;
        }
        if self.accent.len() != 7
            || !self.accent.starts_with('#')
            || !self.accent[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            self.accent = "#C0CCDE".into();
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub prefs: Options,
    pub shortcuts: Vec<Link>,
    pub history: Vec<Link>,
    pub favorites: Vec<Link>,
    pub essentials: Vec<Link>,
    pub searches: Vec<String>,
    pub notes: String,
    pub tabs: Vec<Link>,
    pub selected: usize,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            prefs: Options::default(),
            shortcuts: vec![
                Link::new("YouTube", "https://www.youtube.com/"),
                Link::new("GitHub", "https://github.com/"),
                Link::new("Discord", "https://discord.com/app"),
                Link::new("Gmail", "https://mail.google.com/"),
            ],
            history: vec![],
            favorites: vec![],
            essentials: vec![
                Link::new("YouTube", "https://www.youtube.com/"),
                Link::new("GitHub", "https://github.com/"),
                Link::new("Discord", "https://discord.com/app"),
                Link::new("Gmail", "https://mail.google.com/"),
            ],
            searches: vec![],
            tabs: vec![],
            notes: String::new(),
            selected: 0,
        }
    }
}
impl Profile {
    pub fn load(root: &std::path::Path) -> std::io::Result<Self> {
        let path = root.join("profile.json");
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read(&path)?;
        let data = if raw.starts_with(b"VSP1") {
            security::unprotect_bytes(&raw).unwrap_or_default()
        } else {
            raw
        };
        let Ok(mut p) = serde_json::from_slice::<Self>(&data) else {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let _ = fs::copy(path, root.join(format!("profile-{ts}.bad")));
            return Ok(Self::default());
        };
        p.prefs.sanitize();
        if !root
            .join(format!("images/custom.{}", p.prefs.custom))
            .is_file()
        {
            p.prefs.custom.clear();
            p.prefs.sanitize();
        }
        p.tabs.retain(|l| l.url.is_empty() || cef::is_site(&l.url));
        p.tabs.truncate(80);
        if !p.prefs.restore {
            p.tabs.clear();
        }
        for list in [&mut p.history, &mut p.favorites, &mut p.shortcuts] {
            list.retain(|l| cef::is_site(&l.url));
        }
        if p.prefs.memory_history {
            p.history.clear();
        }
        p.history.truncate(300);
        p.shortcuts.truncate(6);
        Ok(p)
    }
    pub fn save(&self, root: &std::path::Path) -> std::io::Result<()> {
        let file = root.join("profile.new");
        let json = if self.prefs.memory_history && !self.history.is_empty() {
            let mut copy = self.clone();
            copy.history.clear();
            serde_json::to_vec(&copy)?
        } else {
            serde_json::to_vec(self)?
        };
        let payload = if self.prefs.encrypt_profile {
            security::protect_bytes(&json).unwrap_or(json)
        } else {
            json
        };
        fs::write(&file, payload)?;
        fs::rename(file, root.join("profile.json"))
    }
}

pub fn load_vault(root: &std::path::Path) -> Vec<VaultEntry> {
    let path = root.join("vault.dpapi");
    let Ok(raw) = fs::read(&path) else {
        return Vec::new();
    };
    let Some(plain) = security::unprotect_bytes(&raw) else {
        return Vec::new();
    };
    serde_json::from_slice::<Vec<VaultEntry>>(&plain).unwrap_or_default()
}

pub fn save_vault(root: &std::path::Path, items: &[VaultEntry]) -> std::io::Result<()> {
    let json = serde_json::to_vec(items)?;
    let enc = security::protect_bytes(&json)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "DPAPI encrypt failed"))?;
    let tmp = root.join("vault.dpapi.new");
    fs::write(&tmp, enc)?;
    fs::rename(tmp, root.join("vault.dpapi"))
}

pub struct Writer {
    tx: mpsc::Sender<Profile>,
    job: thread::JoinHandle<bool>,
}
impl Writer {
    pub fn new(dir: PathBuf, h: HWND) -> Self {
        let (tx, rx) = mpsc::channel::<Profile>();
        let handle = h as usize;
        let job = thread::spawn(move || {
            let mut ok = true;
            while let Ok(mut p) = rx.recv() {
                while let Ok(next) = rx.try_recv() {
                    p = next;
                }
                let saved = p.save(&dir).is_ok();
                if !saved && ok {
                    unsafe {
                        PostMessageW(handle as HWND, WM_APP + 3, 0, 0);
                    }
                }
                ok = saved;
            }
            ok
        });
        Self { tx, job }
    }
    pub fn save(&self, p: &Profile) {
        let _ = self.tx.send(p.clone());
    }
    pub fn finish(self) -> bool {
        drop(self.tx);
        self.job.join().unwrap_or(false)
    }
}
