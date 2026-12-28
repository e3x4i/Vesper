use super::*;
use serde::{Deserialize, Serialize};
use std::{fs, sync::mpsc, thread};
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Link {
    #[serde(default)] pub pinned:bool,
    pub title: String,
    pub url: String,
}
impl Link {
    pub fn new(title: &str, url: &str) -> Self {
        Self {
            title: title.into(),pinned:false,
            url: url.into(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub theme: u8,
    pub accent: String,
    pub wallpaper: u8,
    pub custom: String,
    pub engine: u8,
    pub clock: bool,
    pub motion: bool,
    pub character: bool,
    pub weather: bool,
    pub transitions: bool,
    pub restore: bool,
    pub preload: bool,
    pub sleep: u32,
    pub saver:saver::Mode,
    pub exceptions:Vec<String>,
    pub rings:bool,
    pub tray:bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            theme: 0,
            accent: "#C0CCDE".into(),
            wallpaper: 0,
            custom: String::new(),
            engine: 0,
            clock: true,
            motion: true,
            character: true,
            weather: true,
            transitions: true,
            restore: true,
            preload: true,
            sleep: 5,saver:saver::Mode::Balanced,exceptions:vec![],rings:true,tray:true,
        }
    }
}
impl Options {
    pub fn sanitize(&mut self) {
        self.exceptions=self.exceptions.iter().filter_map(|s|saver::host(s)).take(100).collect();
        self.exceptions.sort();self.exceptions.dedup();
        if self.theme > 2 {
            self.theme = 0
        }
        if self.engine > 2 {
            self.engine = 0
        }
        if !matches!(self.sleep, 0 | 1 | 5 | 15) {
            self.sleep = 5
        }
        if !matches!(self.custom.as_str(), "jpg" | "jpeg" | "png" | "gif") {
            self.custom.clear();
        }
        if self.wallpaper > 2 || self.wallpaper == 2 && self.custom.is_empty() {
            self.wallpaper = 0
        }
        if self.accent.len() != 7
            || !self.accent.starts_with('#')
            || !self.accent[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            self.accent = "#C0CCDE".into()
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
        let data = fs::read(&path)?;
        let Ok(mut p) = serde_json::from_slice::<Self>(&data) else {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            fs::copy(path, root.join(format!("profile-{ts}.bad")))?;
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
        p.tabs.retain(|l| l.url.is_empty() || web::is_site(&l.url));
        p.tabs.truncate(80);
        if !p.prefs.restore {
            p.tabs.clear()
        }
        for list in [&mut p.history, &mut p.favorites, &mut p.shortcuts] {
            list.retain(|l| web::is_site(&l.url));
        }
        p.history.truncate(300);
        p.shortcuts.truncate(6);
        Ok(p)
    }
    pub fn save(&self, root: &std::path::Path) -> std::io::Result<()> {
        let file = root.join("profile.new");
        fs::write(&file, serde_json::to_vec(self)?)?;
        fs::rename(file, root.join("profile.json"))
    }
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
                    p = next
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
