use super::*;
use std::{env, fs, io::Write, rc::Rc, time::SystemTime};
type Test<T> = Result<T, String>;
fn millis() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis()
}
fn elapsed() -> u128 {
    millis().saturating_sub(env::var("VR_START").unwrap().parse().unwrap())
}
struct Trial {
    run: String,
    origin: String,
    output: std::fs::File,
}
impl Trial {
    fn log(&mut self, line: String) {
        writeln!(self.output, "Rust {} {}", self.run, line).unwrap();
    }
    unsafe fn wait(&self, a: &mut App, name: &str, mut cond: impl FnMut(&App) -> bool) -> Test<()> {
        let now = Instant::now();
        loop {
            a.drain();
            if a.exit || a.broken || a.cur().failed || now.elapsed().as_secs() > 30 {
                return Err(format!(
                    "{} timeout/exit. loading={} title={} failed={}",
                    name,
                    a.cur().loading,
                    a.cur().title,
                    a.cur().failed
                ));
            }
            if cond(a) {
                return Ok(());
            }
            // Pump the real STA loop while polling the same ready predicate as WPF.
            let interval = Instant::now();
            while interval.elapsed() < Duration::from_millis(5) {
                let mut m = MSG::default();
                if PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    a.dispatch(&m);
                    a.drain();
                } else {
                    MsgWaitForMultipleObjectsEx(
                        0,
                        null(),
                        (5 - interval.elapsed().as_millis().min(5)) as u32,
                        QS_ALLINPUT,
                        MWMO_INPUTAVAILABLE,
                    );
                }
            }
        }
    }
    unsafe fn delay(&self, a: &mut App, ms: u128) -> Test<()> {
        let now = Instant::now();
        self.wait(a, "delay", |_| now.elapsed().as_millis() >= ms)
    }
    unsafe fn script(&self, a: &mut App, code: &str) -> Test<String> {
        self.execute(a, false, code)
    }
    unsafe fn execute(&self, a: &mut App, shell: bool, code: &str) -> Test<String> {
        let value = Rc::new(RefCell::new(None));
        let out = value.clone();
        let core = if shell {
            &a.shell.as_ref().ok_or("no shell")?.core
        } else {
            &a.cur().view.as_ref().ok_or("no webview")?.core
        };
        core.ExecuteScript(
            windows::core::PCWSTR(wide(code).as_ptr()),
            &webview2_com::ExecuteScriptCompletedHandler::create(Box::new(move |r, s| {
                *out.borrow_mut() = Some((r, s));
                Ok(())
            })),
        )
        .map_err(|e| e.to_string())?;
        self.wait(a, "script", |_| value.borrow().is_some())?;
        let (hr, s) = value.take().unwrap();
        hr.map_err(|e| e.to_string())?;
        Ok(s)
    }
    unsafe fn load(&self, a: &mut App, n: usize) -> Test<u128> {
        let title = format!("p{n}");
        let addr = format!("{}{n}", self.origin);
        let now = Instant::now();
        a.navigate(&addr);
        self.wait(a, &title, |a| !a.cur().loading && a.cur().title == title)?;
        Ok(now.elapsed().as_millis())
    }
    unsafe fn sample(&self, a: &mut App, state: &str) -> Test<()> {
        let signal = PathBuf::from(env::var_os("VR_SIGNAL").unwrap());
        let text = format!(
            "state={} tabs={} asleep={} discarded={}",
            state,
            a.tabs.len(),
            a.tabs.iter().filter(|t| t.asleep).count(),
            a.tabs.iter().filter(|t| t.saver.discarded).count()
        );
        let tmp = signal.with_extension("tmp");
        fs::write(&tmp, text).unwrap();
        fs::rename(&tmp, &signal).unwrap();
        self.wait(a, "sampler", |_| !signal.exists())
    }
    unsafe fn experiment(&mut self, a: &mut App) -> Test<()> {
        if self.run.starts_with("warm") {
            self.delay(a, 1650)?;
        }
        if self.run == "smoke" {
            self.delay(a, 800)?;
            let home=self.execute(a,true,"[document.getElementById('sky').naturalWidth, document.querySelectorAll('.tab').length,document.querySelectorAll('#quick button').length,document.getElementById('wordmark').offsetHeight>0]")?;
            self.log(format!("home={home}"));
            if home.starts_with("[0,") || !home.ends_with(",1,5,true]") {
                return Err("home did not render".into());
            }
            self.execute(
                a,
                true,
                "document.querySelector('nav [data-act=menu]').click()",
            )?;
            self.delay(a, 250)?;
            self.execute(
                a,
                true,
                "document.querySelector('#menu [data-m=settings]').click()",
            )?;
            self.delay(a, 350)?;
            let settings=self.execute(a,true,"document.querySelector('#settings').offsetHeight>0 && document.querySelectorAll('#sections button').length===6")?;
            if settings != "true" {
                return Err("settings did not render".into());
            }
            self.execute(
                a,
                true,
                "document.querySelector('#settings [data-act=dismiss]').click()",
            )?;
            self.wait(a, "dismiss", |a| a.panel.is_empty())?;
            self.log("settings opened and closed via UI".into());
        }
        let ms = self.load(a, 1)?;
        self.log(format!("first={ms} overall={}", elapsed()));
        let saver_run = matches!(self.run.as_str(), "saver" | "saver50");
        let full = saver_run
            || matches!(
                self.run.as_str(),
                "normal" | "suspend" | "freeze" | "load50"
            );
        if !full && self.run != "smoke" {
            return Ok(());
        }
        if full {
            self.sample(a, "one")?;
        }
        if [
            "file:///C:/",
            "mailto:a@b.com",
            "javascript:alert(1)",
            "https://u:p@example.org/",
        ]
        .iter()
        .any(|s| web::resolve(s, 0, true).is_some())
        {
            return Err("scheme".into());
        }
        self.script(a, "document.querySelector('#draft').value='preserved';window.ticks=0;setInterval(()=>++window.ticks,200)")?;
        let mut times = Vec::new();
        let count = if matches!(self.run.as_str(), "load50" | "saver50") {
            50
        } else if full {
            20
        } else {
            3
        };
        for i in 2..=count {
            a.command("add");
            self.delay(a, 350)?;
            times.push(self.load(a, i)?.to_string());
            if [10, 20, 50].contains(&i) {
                self.sample(a, &format!("open{i}"))?;
            }
        }
        self.log(format!("next={}", times.join(",")));
        if saver_run {
            a.pin(1);
            for t in &mut a.tabs {
                t.last = Instant::now() - Duration::from_secs(3600);
            }
            let expected = count - 3;
            let deadline = Instant::now();
            while a
                .tabs
                .iter()
                .filter(|t| t.saver.discarded && t.view.is_none())
                .count()
                < expected
            {
                if deadline.elapsed().as_secs() > 30 {
                    return Err(format!(
                        "saver discard timeout: discarded={}/{expected}",
                        a.tabs.iter().filter(|t| t.saver.discarded).count()
                    ));
                }
                a.sleep();
                self.delay(a, 250)?;
            }
            // Pinned tab (index 0) and form tab (index 1) must remain live.
            if !a.tabs[0].saver.pinned || a.tabs[0].saver.discarded || a.tabs[0].view.is_none() {
                return Err("pinned tab was discarded".into());
            }
            if a.tabs[1].saver.discarded || a.tabs[1].view.is_none() {
                return Err("form tab was discarded".into());
            }
            self.sample(a, "saved")?;
            self.delay(a, 5000)?;
            self.sample(a, "savedLater")?;
            a.select(1);
            if self.script(a, "document.querySelector('#draft').value")? != "\"preserved\"" {
                return Err("form lost".into());
            }
            let now = Instant::now();
            a.select(2);
            self.wait(a, "reload discarded", |a| {
                !a.cur().saver.discarded && !a.cur().loading && a.cur().view.is_some()
            })?;
            self.log(format!(
                "discarded={expected} form=preserved pinned=kept reload={}",
                now.elapsed().as_millis()
            ));
            while a.tabs.len() > 1 {
                a.close(1);
            }
            self.sample(a, "backToOne")?;
            a.command("home");
            if !a.cur().url.is_empty() || a.cur().view.is_some() {
                return Err("home".into());
            }
            return Ok(());
        }
        let first = a.tabs[0].view.as_ref().unwrap().core.clone();
        let count_before = Rc::new(RefCell::new(None));
        let out = count_before.clone();
        first
            .ExecuteScript(
                windows::core::w!("window.ticks"),
                &webview2_com::ExecuteScriptCompletedHandler::create(Box::new(move |_, s| {
                    *out.borrow_mut() = s.parse::<u64>().ok();
                    Ok(())
                })),
            )
            .map_err(|e| e.to_string())?;
        self.wait(a, "read timer", |_| count_before.borrow().is_some())?;
        let before = count_before.take().unwrap();
        drop(first);
        for t in &mut a.tabs {
            t.last = Instant::now() - Duration::from_secs(360);
        }
        a.sleep();
        self.wait(a, "sleep", |a| {
            a.tabs.iter().filter(|t| t.asleep).count() == count - 1
        })?;
        if full {
            self.sample(a, "sleep")?;
            self.delay(a, 15000)?;
            self.sample(a, "sleepLater")?;
        }
        let now = Instant::now();
        a.select(0);
        if self.script(a, "document.querySelector('#draft').value")? != "\"preserved\"" {
            return Err("form lost".into());
        }
        let wake = now.elapsed().as_millis();
        let after = self
            .script(a, "window.ticks")?
            .parse::<u64>()
            .map_err(|e| e.to_string())?;
        self.log(format!(
            "wake={wake} form=preserved timer_delta={}",
            after.saturating_sub(before)
        ));
        self.delay(a, 450)?;
        if self
            .script(a, "window.ticks")?
            .parse::<u64>()
            .unwrap_or_default()
            <= after
        {
            return Err("timer did not resume".into());
        }
        while a.tabs.len() > 1 {
            a.close(1);
        }
        if full {
            self.sample(a, "backToOne")?;
        } else {
            a.command("bookmark");
            a.command("settings");
            self.wait(a, "settings snapshot", |a| !a.capturing)?;
            a.dismiss();
            a.save();
            if a.p.favorites.is_empty() || a.p.history.len() != 3 {
                return Err("library".into());
            }
            a.command("reopen");
            self.wait(a, "reopen", |a| a.cur().title == "p3" && !a.cur().loading)?;
            a.command("close");
        }
        a.command("home");
        if !a.cur().url.is_empty() || a.cur().view.is_some() {
            return Err("home".into());
        }
        Ok(())
    }
}
pub unsafe fn run(a: &mut App, start: Instant) -> i32 {
    let mut t = Trial {
        run: env::var("VESPER_TRIAL").unwrap(),
        origin: env::var("VR_URL").unwrap(),
        output: fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(env::var_os("VR_LOG").unwrap())
            .unwrap(),
    };
    if let Err(e) = t.wait(a, "local UI", |a| a.online) {
        t.log(format!("FAIL {e}"));
        return 1;
    }
    t.log(format!(
        "render={} internal={}",
        elapsed(),
        start.elapsed().as_millis()
    ));
    match t.experiment(a) {
        Ok(()) => {
            t.log("OK".into());
            0
        }
        Err(e) => {
            t.log(format!("FAIL {e}"));
            1
        }
    }
}
