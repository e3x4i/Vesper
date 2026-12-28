use super::*;
use windows::core::PWSTR;
impl App {
    pub unsafe fn focus(&self, field: &str) {
        if let Some(s) = &self.shell {
            s.focus();
            self.post(json!({"kind":"focus","field":field}))
        }
    }
    pub unsafe fn dismiss(&mut self) {
        if self.panel.is_empty() {
            return;
        }
        self.ticket += 1;
        self.panel.clear();
        self.capturing = false;
        self.post(json!({"kind":"dismiss"}));
        self.layout();
        if !cfg!(feature = "bench") {
            if let Some(v) = &self.cur().view {
                v.focus()
            }
        }
    }
    pub unsafe fn preview(&mut self, n: u64, image: String) {
        if n != self.ticket || self.panel.is_empty() {
            return;
        }
        self.capturing = false;
        KillTimer(self.ui.h, 3);
        self.post(json!({"kind":"panel","name":self.panel,"image":image,"notes":self.p.notes,"history":self.p.history,"favorites":self.p.favorites,"closed":!self.closed.is_empty()}));
        self.layout();
        if let Some(s) = &self.shell {
            s.focus()
        }
        self.update_downloads()
    }
    unsafe fn open(&mut self, name: &str) {
        if name == self.panel {
            self.dismiss();
            return;
        }
        if self.ui.full {
            self.ui.fullscreen(false);
            self.refresh()
        }
        let capture = self.panel.is_empty() && !self.cur().url.is_empty();
        self.panel = name.into();
        self.ticket += 1;
        self.capturing = capture
            && self
                .cur()
                .view
                .as_ref()
                .is_some_and(|v| v.preview(self.ticket));
        if self.capturing {
            SetTimer(self.ui.h, 3, 350, None);
        } else {
            self.preview(self.ticket, String::new())
        }
    }
    pub unsafe fn update_downloads(&self) {
        if self.panel != "downloads" {
            return;
        }
        let items: Vec<_> = self
            .downloads
            .iter()
            .map(|d| {
                let mut state = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                let _ = d.State(&mut state);
                let mut path = PWSTR::null();
                let _ = d.ResultFilePath(&mut path);
                let file = webview2_com::take_pwstr(path);
                let name = file.rsplit(['\\', '/']).next().unwrap_or("File");
                let status = match state {
                    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => "Completed",
                    COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED => "Interrupted",
                    _ => "Downloading",
                };
                json!([name, status])
            })
            .collect();
        self.post(json!({"kind":"downloads","items":items}))
    }
    pub unsafe fn command(&mut self, k: &str) {
        let n = self.tabs.len();
        match k {
            "exit" => self.close_or_tray(),
            "min" => {
                ShowWindow(self.ui.h, SW_MINIMIZE);
            }
            "max" => self.ui.maximize(),
            "drag" => {
                if !self.ui.full {
                    ReleaseCapture();
                    PostMessageW(
                        self.ui.h,
                        WM_NCLBUTTONDOWN,
                        HTCAPTION as _,
                        GetMessagePos() as _,
                    );
                }
            }
            "full" => {
                self.dismiss();
                self.ui.fullscreen(!self.ui.full);
                self.layout();
                self.refresh()
            }
            "escape" => {
                if !self.panel.is_empty() {
                    self.dismiss()
                } else if self.ui.full {
                    self.command("full")
                } else if self.cur().loading {
                    self.command("reload")
                }
            }
            "address" => {
                self.dismiss();
                if self.ui.full {
                    self.command("full")
                }
                self.focus("address")
            }
            "settings" | "history" | "favorites" | "notes" | "engine" | "links" => self.open(k),
            "downloads" => {
                if self.panel.is_empty()
                    && !self.cur().url.is_empty()
                    && self
                        .cur()
                        .view
                        .as_ref()
                        .is_some_and(|w| w.downloads().is_ok())
                {
                    return;
                }
                self.open(k)
            }
            "add" => self.add(Link::default()),
            "close" => self.close(self.at),
            "reopen" => {
                if n < 80 {
                    if let Some(l) = self.closed.pop_front() {
                        self.add(l)
                    }
                }
            }
            "next" => self.select((self.at + 1) % n),
            "prev" => self.select((self.at + n - 1) % n),
            "9" => self.select(n - 1),
            "home" => {
                self.seq += 1;
                self.ui.fullscreen(false);
                let pinned=self.cur().saver.pinned;self.tabs[self.at] = Tab::blank(self.seq);self.tabs[self.at].saver.pinned=pinned;
                self.show()
            }
            "bookmark" => {
                let t = self.cur();
                if t.url.is_empty() {
                    return;
                }
                let l = Link::new(&t.title, &t.url);
                if let Some(i) = self.p.favorites.iter().position(|x| x.url == l.url) {
                    self.p.favorites.remove(i);
                } else {
                    self.p.favorites.insert(0, l)
                }
                self.changed();
                self.refresh();
                self.library()
            }
            "clear" => {
                self.p.history.clear();
                self.closed.clear();
                self.changed();
                self.library()
            }
            "pick" => match shell::choose_image(self.ui.h, &self.root) {
                Ok(Some(ext)) => {
                    self.p.prefs.custom = ext;
                    self.p.prefs.wallpaper = 2;
                    self.changed();
                    self.post(json!({"kind":"custom"}));
                    self.refresh()
                }
                Ok(None) => (),
                Err(_) => send(Event::Notice(
                    "Choose a valid PNG, JPEG or GIF up to 64 MB.",
                )),
            },
            "reload"
                if self.cur().failed || self.cur().view.is_none() && !self.cur().url.is_empty() =>
            {
                if self.cur().loading {
                    self.command("home")
                } else {
                    self.navigate(&self.cur().url.clone())
                }
            }
            "reload" | "hard" | "back" | "forward" | "in" | "out" | "reset" => {
                if let Some(v) = &self.cur().view {
                    match k {
                        "reload" => {
                            let _ = if self.cur().loading {
                                v.core.Stop()
                            } else {
                                v.core.Reload()
                            };
                        }
                        "hard" => v.hard_reload(),
                        "back" => {
                            let _ = v.core.GoBack();
                        }
                        "forward" => {
                            let _ = v.core.GoForward();
                        }
                        _ => {
                            let mut z = 1.;
                            let _ = v.controller.ZoomFactor(&mut z);
                            let _ = v.controller.SetZoomFactor(match k {
                                "in" => (z + 0.1).min(5.),
                                "out" => (z - 0.1).max(0.25),
                                _ => 1.,
                            });
                        }
                    }
                }
            }
            _ => {
                if let Ok(i @ 1..=8) = k.parse::<usize>() {
                    self.select(i - 1)
                }
            }
        }
    }
    unsafe fn library(&self) {
        if matches!(self.panel.as_str(), "history" | "favorites") {
            self.post(json!({"kind":"library","history":self.p.history,"favorites":self.p.favorites,"closed":!self.closed.is_empty()}))
        }
    }
    pub unsafe fn message(&mut self, v: Value) {
        let action = v["action"].as_str().unwrap_or("");
        let s = v["value"].as_str().unwrap_or("");
        let id = v["id"].as_u64().unwrap_or(0);
        match action {
            "ready" => {
                self.online = true;
                self.layout();
                self.refresh();
                if self.cur().url.is_empty() {
                    self.focus("query")
                }
            }
            "go" => self.navigate(s),
            "warm" => {
                if self.cur().url.is_empty() {
                    self.tabs[self.at].last = Instant::now();
                    self.prepare(self.at)
                }
            }
            "new" => {
                if web::is_site(s) {
                    self.add(Link::new("", s))
                }
            }
            "tab" => {
                if let Some(i) = self.index(id) {
                    match s {
                        "select" => self.select(i),
                        "pin"=>self.pin(i),
                        "remove" => {
                            self.dismiss();
                            self.close(i)
                        }
                        "mute" => {
                            if let Some(v) = &self.tabs[i].view {
                                v.toggle_mute()
                            }
                            self.dismiss()
                        }
                        "duplicate" => self.add(Link::new(&self.tabs[i].title, &self.tabs[i].url)),
                        "others" => {
                            self.select(i);
                            for j in (0..self.tabs.len()).rev() {
                                if self.tabs[j].id != id {
                                    self.close(j)
                                }
                            }
                        }
                        "menu" => self.open("tab"),
                        _ => (),
                    }
                }
            }
            "exception"=>{
                let Some(domain)=saver::host(s)else{self.post(json!({"kind":"badSite"}));return};
                let list=&mut self.p.prefs.exceptions;
                if v["remove"]==true{list.retain(|x|x!=&domain)}
                else if !list.contains(&domain){
                    if list.len()>=100{self.post(json!({"kind":"badSite"}));return}
                    list.push(domain);list.sort();
                }
                for t in &mut self.tabs{
                    if (t.asleep||t.pending)&&saver::matches_site(&t.url,list){t.wake(self.native_sleep)}
                }
                self.changed();self.refresh();self.post(json!({"kind":"exceptions"}))
            }
            "options" => {
                if let Ok(mut o) = serde_json::from_value::<profile::Options>(v["value"].clone()) {
                    o.custom = self.p.prefs.custom.clone();o.exceptions=self.p.prefs.exceptions.clone();
                    o.sanitize();
                    if o.saver!=self.p.prefs.saver || o.sleep == 0 && self.p.prefs.sleep != 0 {
                        for t in &mut self.tabs {
                            if t.asleep || t.pending {
                                t.wake(self.native_sleep)
                            }
                        }
                    }
                    if o.hello_lock && !self.p.prefs.hello_lock && !security::verify_windows_hello(self.ui.h) {
                        o.hello_lock = false;
                    }
                    if o.memory_history && !self.p.prefs.memory_history {
                        self.p.history.clear();
                        self.closed.clear();
                    }
                    let tracking_changed = o.tracking_level != self.p.prefs.tracking_level;
                    security::sync_flags(&o);
                    if tracking_changed {
                        if let Some(w) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                            web::apply_tracking_level(&w.core);
                        }
                    }
                    let topbar_changed = o.topbar != self.p.prefs.topbar;
                    if o.theme != self.p.prefs.theme {
                        if let Some(w) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                            w.color(o.theme)
                        }
                    }
                    self.p.prefs = o;
                    if topbar_changed {
                        self.layout();
                    }
                    if self.cur().url.is_empty() {
                        if !self.p.prefs.preload {
                            self.tabs[self.at].view = None
                        } else {
                            self.prepare(self.at)
                        }
                    }
                    self.changed();
                    self.refresh()
                }
            }
            "notesChanged" => {
                self.p.notes = s.chars().take(100000).collect();
                self.changed()
            }
            "remove" => {
                let list = if self.panel == "history" {
                    &mut self.p.history
                } else {
                    &mut self.p.favorites
                };
                list.retain(|l| l.url != s);
                self.changed();
                self.library()
            }
            "shortcut" => {
                let i = id as usize;
                if i > self.p.shortcuts.len() || i >= 6 {
                    return;
                }
                if v["remove"] == true {
                    if i < self.p.shortcuts.len() {
                        self.p.shortcuts.remove(i);
                    }
                } else {
                    let Some(url) = web::resolve(s, self.p.prefs.engine, false) else {
                        self.post(json!({"kind":"invalid"}));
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
                            .unwrap()
                            .host_str()
                            .unwrap_or_default()
                            .into()
                    }
                    let link = Link { title: name, url, pinned:false };
                    if i == self.p.shortcuts.len() {
                        self.p.shortcuts.push(link)
                    } else {
                        self.p.shortcuts[i] = link
                    }
                }
                self.changed();
                self.refresh();
                self.dismiss()
            }
            "dismiss" => self.dismiss(),
            _ => self.command(action),
        }
    }
}
