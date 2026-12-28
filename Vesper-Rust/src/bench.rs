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
        let value = Rc::new(RefCell::new(None));
        let out = value.clone();
        a.cur()
            .view
            .as_ref()
            .ok_or("no webview")?
            .core
            .ExecuteScript(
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
        a.ui.set_url(&format!("{}{n}", self.origin));
        let now = Instant::now();
        a.command(Cmd::Go);
        self.wait(a, &title, |a| !a.cur().loading && a.cur().title == title)?;
        Ok(now.elapsed().as_millis())
    }
    unsafe fn sample(&self, a: &mut App, state: &str) -> Test<()> {
        let signal = PathBuf::from(env::var_os("VR_SIGNAL").unwrap());
        let text = format!(
            "state={} tabs={} asleep={}",
            state,
            a.tabs.len(),
            a.tabs.iter().filter(|t| t.asleep).count()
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
        let ms = self.load(a, 1)?;
        self.log(format!("first={ms} overall={}", elapsed()));
        let full = self.run == "load";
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
        .any(|s| web::resolve(s).is_some())
        {
            return Err("scheme".into());
        }
        self.script(a, "document.querySelector('#draft').value='preserved'")?;
        let mut times = Vec::new();
        let count = if full { 50 } else { 3 };
        for i in 2..=count {
            a.command(Cmd::Add);
            self.delay(a, 350)?;
            times.push(self.load(a, i)?.to_string());
            if [10, 20, 50].contains(&i) {
                self.sample(a, &format!("open{i}"))?;
            }
        }
        self.log(format!("next={}", times.join(",")));
        for t in &mut a.tabs {
            t.last = Instant::now() - Duration::from_secs(360);
        }
        a.sleep(false);
        self.wait(a, "sleep", |a| {
            a.tabs.iter().filter(|t| t.asleep).count() == count - 1
        })?;
        if full {
            self.sample(a, "sleep")?;
        }
        let now = Instant::now();
        a.command(Cmd::Select(0));
        if self.script(a, "document.querySelector('#draft').value")? != "\"preserved\"" {
            return Err("form lost".into());
        }
        self.log(format!("wake={} form=preserved", now.elapsed().as_millis()));
        while a.tabs.len() > 1 {
            a.close(1);
        }
        if full {
            self.sample(a, "backToOne")?;
        } else {
            a.command(Cmd::Reopen);
            self.wait(a, "reopen", |a| a.cur().title == "p3" && !a.cur().loading)?;
            a.command(Cmd::Close);
        }
        a.command(Cmd::Home);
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
