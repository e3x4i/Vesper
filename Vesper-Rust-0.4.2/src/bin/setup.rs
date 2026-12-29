#![windows_subsystem = "windows"]
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    collections::VecDeque,
    env, fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicIsize, Ordering},
        Mutex, OnceLock,
    },
    thread,
    time::Duration,
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{Interface, PCWSTR, PWSTR},
    Win32::{
        Foundation::RECT as WRect,
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Programs, FileOpenDialog, IFileOpenDialog, IShellLinkW,
            SHCreateMemStream, SHGetKnownFolderPath, ShellLink, FOS_FORCEFILESYSTEM,
            FOS_PICKFOLDERS, KF_FLAG_DEFAULT, SIGDN_FILESYSPATH,
        },
    },
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmSetWindowAttribute, Gdi::CreateSolidBrush},
        System::{
            LibraryLoader::GetModuleHandleW,
            Threading::{CreateMutexW, CREATE_NO_WINDOW},
        },
        UI::{
            HiDpi::{
                GetDpiForSystem, SetProcessDpiAwarenessContext,
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            },
            WindowsAndMessaging::*,
        },
    },
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DOC_URL: &str = "https://setup.vesper.invalid/index.html";
const ART_URL: &str = "https://setup.vesper.invalid/mist.png";

const BIN_VESPER: &[u8] = include_bytes!("../../target/release/vesper-rust.exe");
const IMG_MIST: &[u8] = include_bytes!("../../assets/mist.png");
const IMG_NIGHT: &[u8] = include_bytes!("../../assets/night.png");
const LIC_WV2: &[u8] = include_bytes!("../../assets/WebView2-LICENSE.txt");
const NOTICES_WV2: &[u8] = include_bytes!("../../assets/WebView2-NOTICE.txt");
const SETUP_HTML: &str = include_str!("../../ui/setup.html");

const REG_RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const REG_UNINSTALL: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Vesper";

enum Event {
    Env(Option<ICoreWebView2Environment>),
    Ready(Option<ICoreWebView2Controller>),
    Ui(Value),
    Resize,
}

enum WorkerEvent {
    Progress(String, u8),
    Done(String, String),
    Error(String),
    Running,
}

thread_local! {
    static UI_QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}
static WORKER_QUEUE: OnceLock<Mutex<VecDeque<WorkerEvent>>> = OnceLock::new();
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

fn worker_queue() -> &'static Mutex<VecDeque<WorkerEvent>> {
    WORKER_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wake_ui() {
    let hwnd = MAIN_HWND.load(Ordering::Acquire) as HWND;
    if !hwnd.is_null() {
        unsafe {
            PostMessageW(hwnd, WM_APP + 1, 0, 0);
        }
    }
}

fn send(e: Event) {
    UI_QUEUE.with(|q| q.borrow_mut().push_back(e));
    wake_ui();
}

fn send_worker(e: WorkerEvent) {
    if let Ok(mut q) = worker_queue().lock() {
        q.push_back(e);
    }
    wake_ui();
}

fn default_dir() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    base.join("Programs").join("Vesper")
}

fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = take_pwstr(p);
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
}

fn start_menu_lnk() -> Option<PathBuf> {
    known_folder(&FOLDERID_Programs)
        .or_else(|| {
            env::var_os("APPDATA").map(|p| {
                PathBuf::from(p)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Start Menu")
                    .join("Programs")
            })
        })
        .map(|p| p.join("Vesper.lnk"))
}

fn desktop_lnk() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Desktop")))
        .map(|p| p.join("Vesper.lnk"))
}

fn is_browser_running() -> bool {
    unsafe {
        let m = CreateMutexW(null(), 0, w!("Local\\VesperRust042"));
        if m.is_null() {
            return false;
        }
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        CloseHandle(m);
        exists
    }
}

fn reg_query_exists(key: &str, value: &str) -> bool {
    Command::new("reg.exe")
        .args(["query", key, "/v", value])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn reg_add(key: &str, value: &str, data: &str) {
    let _ = Command::new("reg.exe")
        .args(["add", key, "/v", value, "/t", "REG_SZ", "/d", data, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn reg_del_val(key: &str, value: &str) {
    let _ = Command::new("reg.exe")
        .args(["delete", key, "/v", value, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn reg_del_key(key: &str) {
    let _ = Command::new("reg.exe")
        .args(["delete", key, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

unsafe fn create_shortcut(lnk: &Path, target: &Path, workdir: &Path) -> windows::core::Result<()> {
    if let Some(parent) = lnk.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let t = wide(&target.to_string_lossy());
    let w = wide(&workdir.to_string_lossy());
    let d = wide("Vesper Browser");
    link.SetPath(PCWSTR(t.as_ptr()))?;
    link.SetWorkingDirectory(PCWSTR(w.as_ptr()))?;
    link.SetIconLocation(PCWSTR(t.as_ptr()), 0)?;
    link.SetDescription(PCWSTR(d.as_ptr()))?;
    let pf: IPersistFile = link.cast()?;
    let p = wide(&lnk.to_string_lossy());
    pf.Save(PCWSTR(p.as_ptr()), true)?;
    Ok(())
}

unsafe fn pick_folder(owner: HWND, current: &str) -> Option<String> {
    let dialog: IFileOpenDialog =
        CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
    let opts = dialog.GetOptions().ok()?;
    dialog
        .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
        .ok()?;
    let title = wide("Select VESPER installation folder");
    let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
    let _ = current;
    if dialog.Show(Some(windows::Win32::Foundation::HWND(owner))).is_err() {
        return None;
    }
    let item = dialog.GetResult().ok()?;
    let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
    let s = take_pwstr(path);
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn write_files(dir: &Path) -> std::result::Result<PathBuf, String> {
    let images = dir.join("images");
    fs::create_dir_all(&images).map_err(|e| format!("Could not create folder: {e}"))?;
    let exe = dir.join("VesperRust.exe");
    fs::write(&exe, BIN_VESPER).map_err(|e| format!("Could not write VesperRust.exe: {e}"))?;
    fs::write(images.join("mist.png"), IMG_MIST)
        .map_err(|e| format!("Could not write mist.png: {e}"))?;
    fs::write(images.join("night.png"), IMG_NIGHT)
        .map_err(|e| format!("Could not write night.png: {e}"))?;
    fs::write(dir.join("WebView2-LICENSE.txt"), LIC_WV2)
        .map_err(|e| format!("Could not write license: {e}"))?;
    fs::write(dir.join("WebView2-NOTICE.txt"), NOTICES_WV2)
        .map_err(|e| format!("Could not write notices: {e}"))?;
    if let Ok(self_exe) = env::current_exe() {
        let dest = dir.join("Vesper-Setup.exe");
        if self_exe.canonicalize().ok() != dest.canonicalize().ok() {
            let _ = fs::copy(&self_exe, &dest);
        }
    }
    Ok(exe)
}

fn remove_files(dir: &Path) -> std::result::Result<(), String> {
    for rel in [
        "VesperRust.exe",
        "WebView2-LICENSE.txt",
        "WebView2-NOTICE.txt",
        r"images\mist.png",
        r"images\night.png",
    ] {
        let p = dir.join(rel);
        if p.exists() {
            fs::remove_file(&p).map_err(|e| format!("Could not remove {rel}: {e}"))?;
        }
    }
    let _ = fs::remove_dir(dir.join("images"));
    if let Ok(self_exe) = env::current_exe() {
        let dest = dir.join("Vesper-Setup.exe");
        if self_exe.canonicalize().ok() != dest.canonicalize().ok() {
            let _ = fs::remove_file(&dest);
        }
    }
    let _ = fs::remove_dir(dir);
    Ok(())
}

fn do_install(
    dir: PathBuf,
    start: bool,
    desktop: bool,
    autostart: bool,
    touch_system: bool,
    report: impl Fn(&str, u8),
) -> std::result::Result<(), String> {
    if touch_system && is_browser_running() {
        return Err("__RUNNING__".into());
    }
    report("Copying files…", 28);
    let exe = write_files(&dir)?;
    if touch_system {
        report("Creating shortcuts…", 68);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if let Some(lnk) = start_menu_lnk() {
                if start {
                    let _ = create_shortcut(&lnk, &exe, &dir);
                } else {
                    let _ = fs::remove_file(&lnk);
                }
            }
            if let Some(lnk) = desktop_lnk() {
                if desktop {
                    let _ = create_shortcut(&lnk, &exe, &dir);
                } else {
                    let _ = fs::remove_file(&lnk);
                }
            }
            CoUninitialize();
        }
        report("Registering app…", 88);
        let exe_quoted = format!("\"{}\"", exe.display());
        if autostart {
            reg_add(REG_RUN, "Vesper", &exe_quoted);
        } else {
            reg_del_val(REG_RUN, "Vesper");
        }
        let uninst = format!("\"{}\" --uninstall", dir.join("Vesper-Setup.exe").display());
        reg_add(REG_UNINSTALL, "DisplayName", "VESPER");
        reg_add(REG_UNINSTALL, "DisplayVersion", VERSION);
        reg_add(REG_UNINSTALL, "Publisher", "Vesper");
        reg_add(REG_UNINSTALL, "InstallLocation", &dir.to_string_lossy());
        reg_add(REG_UNINSTALL, "DisplayIcon", &exe.to_string_lossy());
        reg_add(REG_UNINSTALL, "UninstallString", &uninst);
    }
    report("Done", 100);
    Ok(())
}

fn do_uninstall(dir: PathBuf, touch_system: bool, report: impl Fn(&str, u8)) -> std::result::Result<(), String> {
    if touch_system && is_browser_running() {
        return Err("__RUNNING__".into());
    }
    report("Removing shortcuts…", 35);
    if touch_system {
        if let Some(lnk) = start_menu_lnk() {
            let _ = fs::remove_file(lnk);
        }
        if let Some(lnk) = desktop_lnk() {
            let _ = fs::remove_file(lnk);
        }
        reg_del_val(REG_RUN, "Vesper");
        reg_del_key(REG_UNINSTALL);
    }
    report("Removing files…", 72);
    remove_files(&dir)?;
    report("Done", 100);
    Ok(())
}

unsafe extern "system" fn wnd_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            send(Event::Resize);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

struct SetupApp {
    hwnd: HWND,
    wv_dir: PathBuf,
    ctrl: Option<ICoreWebView2Controller>,
    core: Option<ICoreWebView2>,
    uninstall_only: bool,
    busy: bool,
}

impl SetupApp {
    unsafe fn post(&self, v: Value) {
        if let Some(core) = &self.core {
            let w = wide(&v.to_string());
            let _ = core.PostWebMessageAsJson(PCWSTR(w.as_ptr()));
        }
    }
    unsafe fn layout(&self) {
        if let Some(c) = &self.ctrl {
            let mut r = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetClientRect(self.hwnd, &mut r);
            let _ = c.SetBounds(WRect {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            });
            let _ = c.SetIsVisible(true);
        }
    }
    unsafe fn send_init(&self, dir: &Path) {
        let installed = dir.join("VesperRust.exe").is_file();
        let start = if installed {
            start_menu_lnk().is_some_and(|p| p.exists())
        } else {
            true
        };
        let desktop = if installed {
            desktop_lnk().is_some_and(|p| p.exists())
        } else {
            true
        };
        let autostart = reg_query_exists(REG_RUN, "Vesper");
        self.post(json!({
            "kind": "init",
            "version": VERSION,
            "dir": dir.to_string_lossy(),
            "installed": installed,
            "start": start,
            "desktop": desktop,
            "autostart": autostart,
            "uninstallOnly": self.uninstall_only,
        }));
    }
    unsafe fn handle_ui(&mut self, v: Value) {
        let action = v["action"].as_str().unwrap_or("");
        match action {
            "ready" => {
                let dir = default_dir();
                self.send_init(&dir);
            }
            "browse" => {
                let cur = v["dir"].as_str().unwrap_or("");
                if let Some(chosen) = pick_folder(self.hwnd, cur) {
                    let p = PathBuf::from(&chosen);
                    let installed = p.join("VesperRust.exe").is_file();
                    self.post(json!({"kind": "dir", "dir": chosen, "installed": installed}));
                }
            }
            "install" => {
                if self.busy {
                    return;
                }
                let dir_str = v["dir"].as_str().unwrap_or("").trim().to_string();
                if dir_str.is_empty() {
                    return;
                }
                let dir = PathBuf::from(&dir_str);
                let start = v["start"].as_bool().unwrap_or(true);
                let desktop = v["desktop"].as_bool().unwrap_or(true);
                let autostart = v["autostart"].as_bool().unwrap_or(false);
                self.busy = true;
                thread::spawn(move || {
                    let res = do_install(dir.clone(), start, desktop, autostart, true, |s, p| {
                        send_worker(WorkerEvent::Progress(s.into(), p));
                        thread::sleep(Duration::from_millis(140));
                    });
                    match res {
                        Ok(()) => send_worker(WorkerEvent::Done(
                            "install".into(),
                            dir.to_string_lossy().into_owned(),
                        )),
                        Err(e) if e == "__RUNNING__" => send_worker(WorkerEvent::Running),
                        Err(e) => send_worker(WorkerEvent::Error(e)),
                    }
                });
            }
            "uninstall" => {
                if self.busy {
                    return;
                }
                let dir_str = v["dir"].as_str().unwrap_or("").trim().to_string();
                let dir = if dir_str.is_empty() {
                    default_dir()
                } else {
                    PathBuf::from(&dir_str)
                };
                self.busy = true;
                thread::spawn(move || {
                    let res = do_uninstall(dir.clone(), true, |s, p| {
                        send_worker(WorkerEvent::Progress(s.into(), p));
                        thread::sleep(Duration::from_millis(140));
                    });
                    match res {
                        Ok(()) => send_worker(WorkerEvent::Done(
                            "uninstall".into(),
                            dir.to_string_lossy().into_owned(),
                        )),
                        Err(e) if e == "__RUNNING__" => send_worker(WorkerEvent::Running),
                        Err(e) => send_worker(WorkerEvent::Error(e)),
                    }
                });
            }
            "launch" => {
                let dir = v["dir"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
                    .unwrap_or_else(default_dir);
                let exe = dir.join("VesperRust.exe");
                let _ = Command::new(&exe).current_dir(&dir).spawn();
                DestroyWindow(self.hwnd);
            }
            "close" => {
                DestroyWindow(self.hwnd);
            }
            _ => {}
        }
    }
    unsafe fn init_webview(&mut self, c: ICoreWebView2Controller) {
        let Ok(core) = c.CoreWebView2() else {
            return;
        };
        if let Ok(s) = core.Settings() {
            let _ = s.SetAreHostObjectsAllowed(false);
            let _ = s.SetAreDefaultContextMenusEnabled(false);
            let _ = s.SetAreDevToolsEnabled(false);
            let _ = s.SetIsZoomControlEnabled(false);
            let _ = s.SetIsStatusBarEnabled(false);
            let _ = s.SetIsWebMessageEnabled(true);
        }
        if let Ok(c2) = c.cast::<ICoreWebView2Controller2>() {
            let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                A: 255,
                R: 11,
                G: 12,
                B: 16,
            });
        }
        let Ok(env) = core.cast::<ICoreWebView2_2>().and_then(|v| v.Environment()) else {
            return;
        };
        let mut token = 0;
        let filter = wide("https://setup.vesper.invalid/*");
        let _ = core.AddWebResourceRequestedFilter(
            PCWSTR(filter.as_ptr()),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        );
        let _ = core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut u = PWSTR::null();
                    a.Request()?.Uri(&mut u)?;
                    let uri = take_pwstr(u);
                    let (bytes, ctype): (&[u8], _) = if uri == DOC_URL {
                        (
                            SETUP_HTML.as_bytes(),
                            windows::core::w!("Content-Type: text/html; charset=utf-8\r\nCache-Control: no-store"),
                        )
                    } else if uri == ART_URL {
                        (
                            IMG_MIST,
                            windows::core::w!("Content-Type: image/png\r\nCache-Control: no-store"),
                        )
                    } else {
                        return Ok(());
                    };
                    if let Some(stream) = SHCreateMemStream(Some(bytes)) {
                        let resp = env.CreateWebResourceResponse(
                            &stream,
                            200,
                            windows::core::w!("OK"),
                            ctype,
                        )?;
                        a.SetResponse(&resp)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        );
        let _ = core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    let mut u = PWSTR::null();
                    a.Uri(&mut u)?;
                    if take_pwstr(u) != DOC_URL {
                        a.SetCancel(true)?;
                    }
                }
                Ok(())
            })),
            &mut token,
        );
        let _ = core.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    let mut s = PWSTR::null();
                    a.WebMessageAsJson(&mut s)?;
                    if let Ok(v) = serde_json::from_str::<Value>(&take_pwstr(s)) {
                        send(Event::Ui(v));
                    }
                }
                Ok(())
            })),
            &mut token,
        );
        let url = wide(DOC_URL);
        let _ = core.Navigate(PCWSTR(url.as_ptr()));
        self.core = Some(core);
        self.ctrl = Some(c);
        self.layout();
    }
    unsafe fn drain(&mut self) {
        while let Some(e) = UI_QUEUE.with(|q| q.borrow_mut().pop_front()) {
            match e {
                Event::Env(Some(env)) => {
                    let h = self.hwnd;
                    let _ = env.CreateCoreWebView2Controller(
                        windows::Win32::Foundation::HWND(h),
                        &CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                            |hr, c| {
                                send(Event::Ready(if hr.is_ok() { c } else { None }));
                                Ok(())
                            },
                        )),
                    );
                }
                Event::Env(None) | Event::Ready(None) => {
                    MessageBoxW(
                        self.hwnd,
                        w!("Microsoft Edge WebView2 Runtime is required to run VESPER Setup."),
                        w!("VESPER Setup"),
                        MB_OK | MB_ICONERROR,
                    );
                    DestroyWindow(self.hwnd);
                }
                Event::Ready(Some(c)) => self.init_webview(c),
                Event::Ui(v) => self.handle_ui(v),
                Event::Resize => self.layout(),
            }
        }
        loop {
            let next = worker_queue().lock().ok().and_then(|mut q| q.pop_front());
            let Some(e) = next else { break };
            match e {
                WorkerEvent::Progress(step, pct) => {
                    self.post(json!({"kind": "progress", "step": step, "pct": pct}));
                }
                WorkerEvent::Done(mode, dir) => {
                    self.busy = false;
                    self.post(json!({"kind": "done", "mode": mode, "dir": dir}));
                }
                WorkerEvent::Running => {
                    self.busy = false;
                    self.post(json!({"kind": "running"}));
                }
                WorkerEvent::Error(msg) => {
                    self.busy = false;
                    self.post(json!({"kind": "error", "message": msg}));
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    // Offline synthetic test hooks (do not touch real Start Menu, Desktop or Registry).
    if args.len() >= 3 && args[1] == "--test-install" {
        let dir = PathBuf::from(&args[2]);
        if let Err(e) = do_install(dir, false, false, false, false, |_, _| {}) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if args.len() >= 3 && args[1] == "--test-uninstall" {
        let dir = PathBuf::from(&args[2]);
        if let Err(e) = do_uninstall(dir, false, |_, _| {}) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let uninstall_only = args.iter().any(|a| a == "--uninstall");

    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let inst = GetModuleHandleW(null());
        let cls = w!("VesperSetupWindow");
        let bg = CreateSolidBrush(0x00100c0b);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: inst,
            lpszClassName: cls,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: bg,
            hIcon: LoadIconW(inst, 1 as _),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let dpi = GetDpiForSystem().max(96) as i32;
        let w = 780 * dpi / 96;
        let h = 504 * dpi / 96;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let title = wide(&format!("VESPER — Setup {VERSION}"));
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let hwnd = CreateWindowExW(
            0,
            cls,
            title.as_ptr(),
            style,
            (sx - w) / 2,
            (sy - h) / 2,
            w,
            h,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        DwmSetWindowAttribute(hwnd, 20, &1u32 as *const _ as _, 4);
        MAIN_HWND.store(hwnd as isize, Ordering::Release);
        ShowWindow(hwnd, SW_SHOW);

        let wv_dir = env::temp_dir().join(format!("VesperSetupWV-{}", std::process::id()));
        let _ = fs::create_dir_all(&wv_dir);
        let wv_w = wide(&wv_dir.to_string_lossy());
        let options = CoreWebView2EnvironmentOptions::default();
        options.set_language("en-US".into());
        let opts: ICoreWebView2EnvironmentOptions = options.into();
        let _ = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(wv_w.as_ptr()),
            &opts,
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|hr, env| {
                send(Event::Env(if hr.is_ok() { env } else { None }));
                Ok(())
            })),
        );

        let mut app = SetupApp {
            hwnd,
            wv_dir: wv_dir.clone(),
            ctrl: None,
            core: None,
            uninstall_only,
            busy: false,
        };
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_APP + 1 {
                app.drain();
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            app.drain();
        }
        app.core = None;
        app.ctrl = None;
        CoUninitialize();
        let _ = fs::remove_dir_all(&app.wv_dir);
    }
}
