#![windows_subsystem = "windows"]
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
use windows::{
    core::{Interface, PCWSTR, PWSTR},
    Win32::{
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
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
        Graphics::{
            Dwm::DwmSetWindowAttribute,
            Gdi::*,
            GdiPlus::{
                GdipCreateFromHDC, GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectI,
                GdipGetImageHeight, GdipGetImageWidth, GdipSetInterpolationMode, GdiplusShutdown,
                GdiplusStartup, GdiplusStartupInput, GpBitmap, GpGraphics,
                InterpolationModeHighQualityBicubic,
            },
        },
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

#[link(name = "gdiplus")]
extern "system" {
    fn GdipCreateBitmapFromStream(stream: *mut std::ffi::c_void, bitmap: *mut *mut GpBitmap)
        -> i32;
}

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        psz_agent: *const u16,
        dw_access_type: u32,
        psz_proxy: *const u16,
        psz_proxy_bypass: *const u16,
        dw_flags: u32,
    ) -> *mut std::ffi::c_void;
    fn WinHttpConnect(
        h_session: *mut std::ffi::c_void,
        pswz_server_name: *const u16,
        n_server_port: u16,
        dw_reserved: u32,
    ) -> *mut std::ffi::c_void;
    fn WinHttpOpenRequest(
        h_connect: *mut std::ffi::c_void,
        pwsz_verb: *const u16,
        pwsz_object_name: *const u16,
        pwsz_version: *const u16,
        pwsz_referrer: *const u16,
        ppwsz_accept_types: *const *const u16,
        dw_flags: u32,
    ) -> *mut std::ffi::c_void;
    fn WinHttpSetOption(
        h_internet: *mut std::ffi::c_void,
        dw_option: u32,
        lp_buffer: *const std::ffi::c_void,
        dw_buffer_length: u32,
    ) -> i32;
    fn WinHttpSendRequest(
        h_request: *mut std::ffi::c_void,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        lp_optional: *mut std::ffi::c_void,
        dw_optional_length: u32,
        dw_total_length: u32,
        dw_context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(
        h_request: *mut std::ffi::c_void,
        lp_reserved: *mut std::ffi::c_void,
    ) -> i32;
    fn WinHttpQueryHeaders(
        h_request: *mut std::ffi::c_void,
        dw_info_level: u32,
        pwsz_name: *const u16,
        lp_buffer: *mut std::ffi::c_void,
        lpdw_buffer_length: *mut u32,
        lpdw_index: *mut u32,
    ) -> i32;
    fn WinHttpReadData(
        h_request: *mut std::ffi::c_void,
        lp_buffer: *mut std::ffi::c_void,
        dw_number_of_bytes_to_read: u32,
        lpdw_number_of_bytes_read: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(h_internet: *mut std::ffi::c_void) -> i32;
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(
        ph_algorithm: *mut *mut std::ffi::c_void,
        psz_alg_id: *const u16,
        psz_implementation: *const u16,
        dw_flags: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(h_algorithm: *mut std::ffi::c_void, dw_flags: u32) -> i32;
    fn BCryptCreateHash(
        h_algorithm: *mut std::ffi::c_void,
        ph_hash: *mut *mut std::ffi::c_void,
        pb_hash_object: *mut u8,
        cb_hash_object: u32,
        pb_secret: *mut u8,
        cb_secret: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptHashData(
        h_hash: *mut std::ffi::c_void,
        pb_input: *const u8,
        cb_input: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptFinishHash(
        h_hash: *mut std::ffi::c_void,
        pb_output: *mut u8,
        cb_output: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptDestroyHash(h_hash: *mut std::ffi::c_void) -> i32;
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("Open file for hash: {e}"))?;
    unsafe {
        let mut alg: *mut std::ffi::c_void = null_mut();
        let alg_id = wide("SHA256");
        if BCryptOpenAlgorithmProvider(&mut alg, alg_id.as_ptr(), null(), 0) != 0 {
            return Err("BCryptOpenAlgorithmProvider failed".into());
        }
        let mut hash: *mut std::ffi::c_void = null_mut();
        if BCryptCreateHash(alg, &mut hash, null_mut(), 0, null_mut(), 0, 0) != 0 {
            BCryptCloseAlgorithmProvider(alg, 0);
            return Err("BCryptCreateHash failed".into());
        }
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = f.read(&mut buf).map_err(|e| format!("Read file: {e}"))?;
            if n == 0 {
                break;
            }
            if BCryptHashData(hash, buf.as_ptr(), n as u32, 0) != 0 {
                BCryptDestroyHash(hash);
                BCryptCloseAlgorithmProvider(alg, 0);
                return Err("BCryptHashData failed".into());
            }
        }
        let mut out = [0u8; 32];
        let st = BCryptFinishHash(hash, out.as_mut_ptr(), 32, 0);
        BCryptDestroyHash(hash);
        BCryptCloseAlgorithmProvider(alg, 0);
        if st != 0 {
            return Err("BCryptFinishHash failed".into());
        }
        let mut hex = String::with_capacity(64);
        for b in out {
            hex.push_str(&format!("{b:02x}"));
        }
        Ok(hex)
    }
}

fn download_payload(
    url_str: &str,
    dest: &Path,
    report: &impl Fn(&str, u8),
) -> Result<(), String> {
    use std::io::Write;
    let parsed = url::Url::parse(url_str).map_err(|e| format!("Invalid URL: {e}"))?;
    let host = parsed.host_str().ok_or("Missing host")?;
    let port = parsed.port_or_known_default().unwrap_or(443);
    let mut path_q = parsed.path().to_string();
    if let Some(q) = parsed.query() {
        path_q.push('?');
        path_q.push_str(q);
    }

    unsafe {
        let agent = wide(&format!("VesperSetup/{VERSION}"));
        // WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY = 4
        let session = WinHttpOpen(agent.as_ptr(), 4, null(), null(), 0);
        if session.is_null() {
            return Err("Could not initialize WinHTTP.".into());
        }
        // Enable automatic redirects (WINHTTP_OPTION_REDIRECT_POLICY = 88, ALWAYS = 2)
        let redir: u32 = 2;
        WinHttpSetOption(session, 88, &redir as *const u32 as _, 4);

        let w_host = wide(host);
        let conn = WinHttpConnect(session, w_host.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("Could not connect to download server.".into());
        }
        let w_verb = wide("GET");
        let w_path = wide(&path_q);
        // WINHTTP_FLAG_SECURE = 0x00800000
        let req = WinHttpOpenRequest(
            conn,
            w_verb.as_ptr(),
            w_path.as_ptr(),
            null(),
            null(),
            null(),
            0x00800000,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Could not open HTTP request.".into());
        }
        if WinHttpSendRequest(req, null(), 0, null_mut(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req, null_mut()) == 0
        {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Download failed. Check your internet connection.".into());
        }

        // WINHTTP_QUERY_STATUS_CODE (19) | WINHTTP_QUERY_FLAG_NUMBER (0x20000000)
        let mut status: u32 = 0;
        let mut sz: u32 = 4;
        WinHttpQueryHeaders(
            req,
            19 | 0x20000000,
            null(),
            &mut status as *mut u32 as _,
            &mut sz,
            null_mut(),
        );
        if status != 200 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("Server returned HTTP {status} while downloading VESPER."));
        }

        // WINHTTP_QUERY_CONTENT_LENGTH = 5
        let mut cl_buf = [0u16; 32];
        let mut cl_bytes = (cl_buf.len() * 2) as u32;
        let total: u64 = if WinHttpQueryHeaders(
            req,
            5,
            null(),
            cl_buf.as_mut_ptr() as _,
            &mut cl_bytes,
            null_mut(),
        ) != 0
        {
            let len = (cl_bytes as usize / 2).min(cl_buf.len());
            String::from_utf16_lossy(&cl_buf[..len])
                .trim_matches('\0')
                .trim()
                .parse()
                .unwrap_or(0)
        } else {
            0
        };

        let mut file = fs::File::create(dest).map_err(|e| format!("Create temp archive: {e}"))?;
        let mut buf = vec![0u8; 64 * 1024];
        let mut got: u64 = 0;
        let mut last_pct: u8 = 0;

        loop {
            let mut read: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr() as _, buf.len() as u32, &mut read) == 0 {
                WinHttpCloseHandle(req);
                WinHttpCloseHandle(conn);
                WinHttpCloseHandle(session);
                return Err("Connection interrupted during download.".into());
            }
            if read == 0 {
                break;
            }
            file.write_all(&buf[..read as usize])
                .map_err(|e| format!("Write temp archive: {e}"))?;
            got += read as u64;
            let pct = if total > 0 {
                (6 + (got * 64 / total).min(64)) as u8
            } else {
                35
            };
            if pct != last_pct || got == read as u64 {
                last_pct = pct;
                let mb_got = got as f64 / (1024.0 * 1024.0);
                if total > 0 {
                    let mb_tot = total as f64 / (1024.0 * 1024.0);
                    report(&format!("Downloading VESPER {VERSION}… ({mb_got:.1} / {mb_tot:.1} MiB)"), pct);
                } else {
                    report(&format!("Downloading VESPER {VERSION}… ({mb_got:.1} MiB)"), pct);
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        Ok(())
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PAYLOAD_URL: &str = concat!(
    "https://github.com/e3x4i/Vesper/releases/download/v",
    env!("CARGO_PKG_VERSION"),
    "/Vesper-",
    env!("CARGO_PKG_VERSION"),
    "-win64.zip"
);
const PAYLOAD_SHA256: &str = match option_env!("VESPER_PAYLOAD_SHA256") {
    Some(s) => s,
    None => "",
};
const IMG_MIST: &[u8] = include_bytes!("../../assets/mist.png");
const REG_RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const REG_UNINSTALL: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Vesper";
const REG_UNINSTALL_LEGACY_CEF: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperCEF";

#[derive(Clone, Copy, PartialEq, Eq)]
enum InstallMode {
    Install,
    Update,
    Repair,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Form,
    Progress,
    DoneInstall,
    DoneUninstall,
}

enum WorkerEvent {
    Progress(String, u8),
    Done(bool, String), // is_uninstall, dir
    Running,
    Error(String),
}

static WORKER_Q: OnceLock<Mutex<VecDeque<WorkerEvent>>> = OnceLock::new();
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

fn worker_q() -> &'static Mutex<VecDeque<WorkerEvent>> {
    WORKER_Q.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn send_worker(ev: WorkerEvent) {
    if let Ok(mut q) = worker_q().lock() {
        q.push_back(ev);
    }
    let h = MAIN_HWND.load(Ordering::Acquire) as HWND;
    if !h.is_null() {
        unsafe {
            PostMessageW(h, WM_APP + 1, 0, 0);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn take_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *p.0.add(len) != 0 {
        len += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p.0, len));
    CoTaskMemFree(Some(p.0 as _));
    s
}

fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = take_pwstr(p);
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
}

fn reg_query_sz(key: &str, value: &str) -> Option<String> {
    let out = Command::new("reg.exe")
        .args(["query", key, "/v", value])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if let Some(pos) = line.find("REG_SZ") {
            let val = line[pos + 6..].trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn dir_has_vesper(dir: &Path) -> bool {
    dir.join("VesperCEF.exe").is_file()
        || dir.join("VesperRust.exe").is_file()
        || dir.join("Vesper.exe").is_file()
}

fn detect_mode(dir: &Path) -> InstallMode {
    if !dir_has_vesper(dir) {
        return InstallMode::Install;
    }
    if dir.join("VesperCEF.exe").is_file() {
        if let Some(ver) = reg_query_sz(REG_UNINSTALL, "DisplayVersion")
            .or_else(|| reg_query_sz(REG_UNINSTALL_LEGACY_CEF, "DisplayVersion"))
        {
            if ver.trim() == VERSION {
                return InstallMode::Repair;
            }
        }
    }
    InstallMode::Update
}

fn default_dir() -> PathBuf {
    if let Some(loc) = reg_query_sz(REG_UNINSTALL, "InstallLocation") {
        let p = PathBuf::from(&loc);
        if dir_has_vesper(&p) {
            return p;
        }
    }
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    base.join("Programs").join("Vesper")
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
        let m = CreateMutexW(null(), 0, w!("Local\\VesperCef050"));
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
    let icon_src = workdir.join("VesperCEF.dll");
    let icon_path = if icon_src.is_file() { &icon_src } else { target };
    let ic = wide(&icon_path.to_string_lossy());
    link.SetPath(PCWSTR(t.as_ptr()))?;
    link.SetWorkingDirectory(PCWSTR(w.as_ptr()))?;
    link.SetIconLocation(PCWSTR(ic.as_ptr()), 0)?;
    link.SetDescription(PCWSTR(d.as_ptr()))?;
    let pf: IPersistFile = link.cast()?;
    let p = wide(&lnk.to_string_lossy());
    pf.Save(PCWSTR(p.as_ptr()), true)?;
    Ok(())
}

unsafe fn pick_folder(owner: HWND) -> Option<String> {
    let dialog: IFileOpenDialog =
        CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
    let opts = dialog.GetOptions().ok()?;
    dialog
        .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
        .ok()?;
    let title = wide("Select VESPER installation folder");
    let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
    if dialog
        .Show(Some(windows::Win32::Foundation::HWND(owner)))
        .is_err()
    {
        return None;
    }
    let item = dialog.GetResult().ok()?;
    let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
    let s = take_pwstr(path);
    (!s.is_empty()).then_some(s)
}

fn do_install(
    dir: PathBuf,
    start: bool,
    desktop: bool,
    autostart: bool,
    touch_system: bool,
    local_payload: Option<PathBuf>,
    report: impl Fn(&str, u8),
) -> Result<(), String> {
    if touch_system && is_browser_running() {
        return Err("__RUNNING__".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create folder: {e}"))?;
    let self_exe = env::current_exe().map_err(|e| format!("Cannot locate setup exe: {e}"))?;

    let temp_zip = env::temp_dir().join(format!(
        "vesper-payload-{}-{}.zip",
        VERSION,
        std::process::id()
    ));
    let (archive_path, cleanup_zip) = if let Some(lp) = local_payload {
        (lp, false)
    } else {
        report(&format!("Connecting to GitHub Releases…"), 6);
        download_payload(PAYLOAD_URL, &temp_zip, &report)?;
        (temp_zip.clone(), true)
    };

    if !PAYLOAD_SHA256.is_empty() {
        report("Verifying package integrity (SHA-256)…", 72);
        let actual = sha256_file(&archive_path)?;
        if !actual.eq_ignore_ascii_case(PAYLOAD_SHA256) {
            if cleanup_zip {
                let _ = fs::remove_file(&archive_path);
            }
            return Err("Downloaded package failed SHA-256 verification.".into());
        }
    }

    report("Extracting Chromium & VESPER…", 78);
    let out = Command::new("tar.exe")
        .args([
            "-xf",
            &archive_path.to_string_lossy(),
            "-C",
            &dir.to_string_lossy(),
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Could not run tar.exe: {e}"))?;
    if cleanup_zip {
        let _ = fs::remove_file(&archive_path);
    }
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Extraction failed: {}", stderr.trim()));
    }
    let exe = dir.join("VesperCEF.exe");
    if !exe.is_file() {
        return Err("VesperCEF.exe not found after extraction.".into());
    }
    let setup_copy = dir.join("Vesper-Setup.exe");
    if self_exe.canonicalize().ok() != setup_copy.canonicalize().ok() {
        let _ = fs::copy(&self_exe, &setup_copy);
    }

    if touch_system {
        report("Creating shortcuts…", 88);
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
        report("Registering app…", 90);
        let exe_q = format!("\"{}\"", exe.display());
        if autostart {
            reg_add(REG_RUN, "Vesper", &exe_q);
        } else {
            reg_del_val(REG_RUN, "Vesper");
        }
        let uninst = format!("\"{}\" --uninstall", setup_copy.display());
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

fn do_uninstall(dir: PathBuf, touch_system: bool, report: impl Fn(&str, u8)) -> Result<(), String> {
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
        reg_del_key(REG_UNINSTALL_LEGACY_CEF);
    }
    report("Removing files…", 75);
    let self_canon = env::current_exe().ok().and_then(|p| p.canonicalize().ok());
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if self_canon.is_some() && p.canonicalize().ok() == self_canon {
                continue;
            }
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
    }
    let _ = fs::remove_dir(&dir);
    report("Done", 100);
    Ok(())
}

// ---------- Native dark double-buffered GDI/GDI+ UI (Zero WebView2 / Zero Edge!) ----------

struct HitRect {
    id: u32,
    r: RECT,
}

const HIT_BROWSE: u32 = 1;
const HIT_CHK_START: u32 = 2;
const HIT_CHK_DESK: u32 = 3;
const HIT_CHK_AUTO: u32 = 4;
const HIT_PRIMARY: u32 = 5;
const HIT_SECONDARY: u32 = 6;

struct UiState {
    hwnd: HWND,
    dpi: i32,
    screen: Screen,
    mode: InstallMode,
    dir: PathBuf,
    start: bool,
    desktop: bool,
    autostart: bool,
    prog_title: String,
    prog_step: String,
    prog_pct: u8,
    done_sub: String,
    hover: u32,
    hits: Vec<HitRect>,
    art: *mut GpBitmap,
    busy: bool,
}

thread_local! {
    static UI: RefCell<Option<UiState>> = const { RefCell::new(None) };
}

fn sc(v: i32, dpi: i32) -> i32 {
    v * dpi / 96
}

fn pt_in(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

unsafe fn make_font(dpi: i32, px: i32, weight: i32) -> HFONT {
    CreateFontW(
        -sc(px, dpi),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w!("Segoe UI"),
    )
}

unsafe fn fill_round(dc: HDC, r: RECT, rad: i32, fill: u32, border: Option<u32>) {
    let br = CreateSolidBrush(fill);
    let pen = match border {
        Some(c) => CreatePen(PS_SOLID, 1, c),
        None => CreatePen(PS_NULL, 0, 0),
    };
    let old_b = SelectObject(dc, br as _);
    let old_p = SelectObject(dc, pen as _);
    RoundRect(dc, r.left, r.top, r.right, r.bottom, rad, rad);
    SelectObject(dc, old_b);
    SelectObject(dc, old_p);
    DeleteObject(br as _);
    DeleteObject(pen as _);
}

unsafe fn draw_text(dc: HDC, font: HFONT, color: u32, text: &str, mut r: RECT, flags: u32) {
    let old = SelectObject(dc, font as _);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT as i32);
    let w = wide(text);
    DrawTextW(dc, w.as_ptr(), (w.len() - 1) as i32, &mut r, flags | DT_NOPREFIX);
    SelectObject(dc, old);
}

unsafe fn paint(st: &mut UiState) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(st.hwnd, &mut ps);
    let mut cr = RECT::default();
    GetClientRect(st.hwnd, &mut cr);
    let w = cr.right.max(1);
    let h = cr.bottom.max(1);
    let d = st.dpi;

    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp as _);

    // Colors (BGR format for Win32 COLORREF)
    let c_panel = 0x00181311; // #111318
    let c_field = 0x00221B18; // #181b22
    let c_line = 0x00342A26; // #262a34
    let c_hover = 0x002F2521;
    let c_text = 0x00FBF5F4;
    let c_muted = 0x00B0A29B;
    let c_white = 0x00FFFFFF;
    let c_white_h = 0x00F2EAE7;
    let c_ink = 0x00140F0D;
    let c_danger = 0x00848AFF;

    let bg = CreateSolidBrush(c_panel);
    FillRect(mem, &cr, bg);
    DeleteObject(bg as _);

    let art_w = sc(288, d);
    // Left art column via GDI+ (clip MUST be set on DC before GdipCreateFromHDC
    // and cleared AFTER GdipDeleteGraphics — mixing GDI calls while GpGraphics is live breaks clipping!)
    if !st.art.is_null() {
        let clip = CreateRectRgn(0, 0, art_w, h);
        SelectClipRgn(mem, clip);
        let mut g: *mut GpGraphics = null_mut();
        if GdipCreateFromHDC(mem, &mut g) == 0 && !g.is_null() {
            let mut iw = 0u32;
            let mut ih = 0u32;
            GdipGetImageWidth(st.art as _, &mut iw);
            GdipGetImageHeight(st.art as _, &mut ih);
            GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
            let scale = (art_w as f32 / iw.max(1) as f32).max(h as f32 / ih.max(1) as f32);
            let dw = (iw as f32 * scale) as i32;
            let dh = (ih as f32 * scale) as i32;
            let ox = -((dw - art_w) * 28 / 100);
            let oy = -((dh - h) * 14 / 100);
            GdipDrawImageRectI(g, st.art as _, ox, oy, dw, dh);
            GdipDeleteGraphics(g);
        }
        SelectClipRgn(mem, null_mut());
        DeleteObject(clip as _);
    }

    // Smooth vertical dark gradient scrim over bottom of left art column
    {
        let grad_h = sc(128, d).max(1);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = 1;
        bmi.bmiHeader.biHeight = -grad_h; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut std::ffi::c_void = null_mut();
        let gdc = CreateCompatibleDC(mem);
        let gbmp = CreateDIBSection(gdc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if !gbmp.is_null() && !bits.is_null() {
            let old_g = SelectObject(gdc, gbmp as _);
            let px_slice = std::slice::from_raw_parts_mut(bits as *mut u32, grad_h as usize);
            for y in 0..grad_h as usize {
                let t = y as f32 / (grad_h as f32 - 1.0).max(1.0);
                let a = (t * t * 215.0) as u32; // quadratic ease to ~84% dark
                let r = (10 * a / 255) & 0xFF;
                let g_c = (11 * a / 255) & 0xFF;
                let b = (16 * a / 255) & 0xFF;
                px_slice[y] = (a << 24) | (r << 16) | (g_c << 8) | b;
            }
            let bf = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            GdiAlphaBlend(mem, 0, h - grad_h, art_w, grad_h, gdc, 0, 0, 1, grad_h, bf);
            SelectObject(gdc, old_g);
            DeleteObject(gbmp as _);
        }
        DeleteDC(gdc);
    }

    // Crisp right panel background fill (guarantees zero bleed from left art)
    let panel_br = CreateSolidBrush(c_panel);
    FillRect(
        mem,
        &RECT {
            left: art_w,
            top: 0,
            right: w,
            bottom: h,
        },
        panel_br,
    );
    DeleteObject(panel_br as _);

    // Vector Vesper V logo + spaced VESPER wordmark over bottom gradient (matching 0.4.4)
    {
        let lx = sc(22, d) as f32;
        let ly = (h - sc(50, d)) as f32;
        let sx = sc(30, d) as f32 / 234.0;
        let sy = sc(23, d) as f32 / 175.0;
        let pt = |vx: f32, vy: f32| POINT {
            x: (lx + (vx - 12.0) * sx).round() as i32,
            y: (ly + (vy - 43.0) * sy).round() as i32,
        };
        let wbr = CreateSolidBrush(c_white);
        let wpen = CreatePen(PS_NULL, 0, 0);
        let ob = SelectObject(mem, wbr as _);
        let op = SelectObject(mem, wpen as _);
        let left_wing = [pt(12.0, 43.0), pt(66.0, 43.0), pt(132.0, 169.0), pt(106.0, 218.0)];
        let right_wing = [pt(116.0, 218.0), pt(202.0, 43.0), pt(246.0, 43.0), pt(157.0, 218.0)];
        let mid_tri = [pt(90.0, 43.0), pt(165.0, 43.0), pt(131.0, 109.0)];
        Polygon(mem, left_wing.as_ptr(), left_wing.len() as i32);
        Polygon(mem, right_wing.as_ptr(), right_wing.len() as i32);
        Polygon(mem, mid_tri.as_ptr(), mid_tri.len() as i32);
        SelectObject(mem, ob);
        SelectObject(mem, op);
        DeleteObject(wbr as _);
        DeleteObject(wpen as _);
    }
    let f_brand = make_font(d, 24, 700);
    draw_text(
        mem,
        f_brand,
        c_white,
        "V E S P E R",
        RECT {
            left: sc(60, d),
            top: h - sc(54, d),
            right: art_w - sc(12, d),
            bottom: h - sc(18, d),
        },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    DeleteObject(f_brand as _);

    // Divider line
    let div_br = CreateSolidBrush(c_line);
    FillRect(
        mem,
        &RECT {
            left: art_w,
            top: 0,
            right: art_w + 1,
            bottom: h,
        },
        div_br,
    );
    DeleteObject(div_br as _);

    // Right panel
    let px = art_w + sc(34, d);
    let pr = w - sc(34, d);
    let pw = (pr - px).max(100);

    let f_meta_b = make_font(d, 12, 600);
    let f_meta = make_font(d, 12, 400);
    let f_h1 = make_font(d, 25, 600);
    let f_sub = make_font(d, 13, 400);
    let f_lbl = make_font(d, 12, 400);
    let f_btn = make_font(d, 14, 600);
    let f_chk = make_font(d, 13, 400);

    draw_text(
        mem,
        f_meta_b,
        c_text,
        "VESPER",
        RECT {
            left: px,
            top: sc(26, d),
            right: px + sc(62, d),
            bottom: sc(46, d),
        },
        DT_LEFT | DT_SINGLELINE,
    );
    draw_text(
        mem,
        f_meta,
        c_muted,
        &format!("Windows x64 / {VERSION}"),
        RECT {
            left: px + sc(66, d),
            top: sc(26, d),
            right: pr,
            bottom: sc(46, d),
        },
        DT_LEFT | DT_SINGLELINE,
    );

    st.hits.clear();

    match st.screen {
        Screen::Form => {
            let is_installed = st.mode != InstallMode::Install;
            let (title, sub, primary_lbl) = match st.mode {
                InstallMode::Update => (
                    "Update VESPER?",
                    "Minimal top bar, dropdown menu, selectable toolbar icons, bold home clock and Privacy & Security. Tabs, bookmarks and settings are preserved.",
                    format!("Update to {VERSION}"),
                ),
                InstallMode::Repair => (
                    "VESPER is already installed",
                    "Repair browser files or update shortcuts. Tabs, bookmarks and settings are preserved.",
                    "Repair VESPER".into(),
                ),
                InstallMode::Install => (
                    "Install VESPER",
                    "Choose folder and shortcuts. The browser will be available in your Windows profile.",
                    "Install VESPER".into(),
                ),
            };
            draw_text(
                mem,
                f_h1,
                c_text,
                title,
                RECT {
                    left: px,
                    top: sc(54, d),
                    right: pr,
                    bottom: sc(90, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_sub,
                c_muted,
                sub,
                RECT {
                    left: px,
                    top: sc(94, d),
                    right: pr,
                    bottom: sc(146, d),
                },
                DT_LEFT | DT_WORDBREAK,
            );
            draw_text(
                mem,
                f_lbl,
                c_muted,
                "VESPER folder",
                RECT {
                    left: px,
                    top: sc(154, d),
                    right: pr,
                    bottom: sc(174, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            let btn_w = sc(78, d);
            let gap = sc(8, d);
            let path_r = RECT {
                left: px,
                top: sc(176, d),
                right: pr - btn_w - gap,
                bottom: sc(214, d),
            };
            fill_round(mem, path_r, sc(10, d), c_field, Some(c_line));
            draw_text(
                mem,
                f_chk,
                c_text,
                &st.dir.to_string_lossy(),
                RECT {
                    left: path_r.left + sc(12, d),
                    top: path_r.top,
                    right: path_r.right - sc(10, d),
                    bottom: path_r.bottom,
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS,
            );
            let br_r = RECT {
                left: pr - btn_w,
                top: sc(176, d),
                right: pr,
                bottom: sc(214, d),
            };
            fill_round(
                mem,
                br_r,
                sc(10, d),
                if st.hover == HIT_BROWSE { c_hover } else { c_field },
                Some(c_line),
            );
            draw_text(
                mem,
                f_chk,
                c_text,
                "Change",
                br_r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.hits.push(HitRect {
                id: HIT_BROWSE,
                r: br_r,
            });

            // 3 Checkboxes
            let checks = [
                (HIT_CHK_START, st.start, "Add to Start menu"),
                (HIT_CHK_DESK, st.desktop, "Create Desktop shortcut"),
                (HIT_CHK_AUTO, st.autostart, "Launch on Windows startup"),
            ];
            let mut cy = sc(232, d);
            for (cid, checked, label) in checks {
                let row = RECT {
                    left: px,
                    top: cy,
                    right: pr,
                    bottom: cy + sc(26, d),
                };
                let box_r = RECT {
                    left: px,
                    top: cy + sc(4, d),
                    right: px + sc(18, d),
                    bottom: cy + sc(22, d),
                };
                fill_round(
                    mem,
                    box_r,
                    sc(6, d),
                    if checked { c_white } else { c_field },
                    Some(if checked { c_white } else { 0x00605048 }),
                );
                if checked {
                    let f_tick = make_font(d, 12, 700);
                    draw_text(
                        mem,
                        f_tick,
                        c_ink,
                        "✓",
                        box_r,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    DeleteObject(f_tick as _);
                }
                draw_text(
                    mem,
                    f_chk,
                    c_text,
                    label,
                    RECT {
                        left: px + sc(28, d),
                        top: cy,
                        right: pr,
                        bottom: cy + sc(26, d),
                    },
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                st.hits.push(HitRect { id: cid, r: row });
                cy += sc(31, d);
            }

            // Primary button
            let p_top = if is_installed { h - sc(108, d) } else { h - sc(74, d) };
            let p_r = RECT {
                left: px,
                top: p_top,
                right: pr,
                bottom: p_top + sc(44, d),
            };
            fill_round(
                mem,
                p_r,
                sc(11, d),
                if st.hover == HIT_PRIMARY { c_white_h } else { c_white },
                None,
            );
            draw_text(
                mem,
                f_btn,
                c_ink,
                &primary_lbl,
                p_r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.hits.push(HitRect {
                id: HIT_PRIMARY,
                r: p_r,
            });

            if is_installed {
                let s_r = RECT {
                    left: px,
                    top: p_r.bottom + sc(10, d),
                    right: pr,
                    bottom: p_r.bottom + sc(44, d),
                };
                if st.hover == HIT_SECONDARY {
                    fill_round(mem, s_r, sc(10, d), 0x001E1928, None);
                }
                draw_text(
                    mem,
                    f_chk,
                    if st.hover == HIT_SECONDARY { c_danger } else { c_muted },
                    "Uninstall browser",
                    s_r,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                st.hits.push(HitRect {
                    id: HIT_SECONDARY,
                    r: s_r,
                });
            }
        }
        Screen::Progress => {
            draw_text(
                mem,
                f_h1,
                c_text,
                &st.prog_title,
                RECT {
                    left: px,
                    top: sc(56, d),
                    right: pr,
                    bottom: sc(92, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_sub,
                c_muted,
                "Please wait for the operation to finish.",
                RECT {
                    left: px,
                    top: sc(96, d),
                    right: pr,
                    bottom: sc(122, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_chk,
                c_muted,
                &st.prog_step,
                RECT {
                    left: px,
                    top: sc(158, d),
                    right: pr - sc(50, d),
                    bottom: sc(180, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_chk,
                c_text,
                &format!("{}%", st.prog_pct),
                RECT {
                    left: pr - sc(50, d),
                    top: sc(158, d),
                    right: pr,
                    bottom: sc(180, d),
                },
                DT_RIGHT | DT_SINGLELINE,
            );
            let bar_r = RECT {
                left: px,
                top: sc(190, d),
                right: pr,
                bottom: sc(198, d),
            };
            fill_round(mem, bar_r, sc(6, d), 0x0029201C, None);
            let fill_w = (pw as u32 * st.prog_pct as u32 / 100) as i32;
            if fill_w > 0 {
                let fill_r = RECT {
                    left: px,
                    top: sc(190, d),
                    right: px + fill_w.max(sc(8, d)),
                    bottom: sc(198, d),
                };
                fill_round(mem, fill_r, sc(6, d), c_white, None);
            }
            if st.prog_pct >= 100 {
                let cx = px + pw / 2;
                let cy = sc(258, d);
                let rad = sc(22, d);
                let circle_r = RECT {
                    left: cx - rad,
                    top: cy - rad,
                    right: cx + rad,
                    bottom: cy + rad,
                };
                fill_round(mem, circle_r, rad * 2, c_white, None);
                let f_ok = make_font(d, 22, 700);
                draw_text(
                    mem,
                    f_ok,
                    c_ink,
                    "✓",
                    circle_r,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                DeleteObject(f_ok as _);
            }
        }
        Screen::DoneInstall => {
            draw_text(
                mem,
                f_h1,
                c_text,
                "All set",
                RECT {
                    left: px,
                    top: sc(56, d),
                    right: pr,
                    bottom: sc(92, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_sub,
                c_muted,
                &st.done_sub,
                RECT {
                    left: px,
                    top: sc(96, d),
                    right: pr,
                    bottom: sc(136, d),
                },
                DT_LEFT | DT_WORDBREAK,
            );
            draw_text(
                mem,
                f_lbl,
                c_muted,
                "VESPER folder",
                RECT {
                    left: px,
                    top: sc(146, d),
                    right: pr,
                    bottom: sc(166, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            let path_r = RECT {
                left: px,
                top: sc(168, d),
                right: pr,
                bottom: sc(206, d),
            };
            fill_round(mem, path_r, sc(10, d), c_field, Some(c_line));
            draw_text(
                mem,
                f_chk,
                c_text,
                &st.dir.to_string_lossy(),
                RECT {
                    left: path_r.left + sc(12, d),
                    top: path_r.top,
                    right: path_r.right - sc(12, d),
                    bottom: path_r.bottom,
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS,
            );
            let p_r = RECT {
                left: px,
                top: h - sc(108, d),
                right: pr,
                bottom: h - sc(64, d),
            };
            fill_round(
                mem,
                p_r,
                sc(11, d),
                if st.hover == HIT_PRIMARY { c_white_h } else { c_white },
                None,
            );
            draw_text(
                mem,
                f_btn,
                c_ink,
                "Launch VESPER",
                p_r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.hits.push(HitRect {
                id: HIT_PRIMARY,
                r: p_r,
            });
            let s_r = RECT {
                left: px,
                top: p_r.bottom + sc(10, d),
                right: pr,
                bottom: p_r.bottom + sc(44, d),
            };
            if st.hover == HIT_SECONDARY {
                fill_round(mem, s_r, sc(10, d), c_hover, None);
            }
            draw_text(
                mem,
                f_chk,
                c_muted,
                "Close",
                s_r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.hits.push(HitRect {
                id: HIT_SECONDARY,
                r: s_r,
            });
        }
        Screen::DoneUninstall => {
            draw_text(
                mem,
                f_h1,
                c_text,
                "VESPER uninstalled",
                RECT {
                    left: px,
                    top: sc(56, d),
                    right: pr,
                    bottom: sc(92, d),
                },
                DT_LEFT | DT_SINGLELINE,
            );
            draw_text(
                mem,
                f_sub,
                c_muted,
                "Your profile and personal data remain on this PC.",
                RECT {
                    left: px,
                    top: sc(96, d),
                    right: pr,
                    bottom: sc(136, d),
                },
                DT_LEFT | DT_WORDBREAK,
            );
            let p_r = RECT {
                left: px,
                top: h - sc(74, d),
                right: pr,
                bottom: h - sc(30, d),
            };
            fill_round(
                mem,
                p_r,
                sc(11, d),
                if st.hover == HIT_PRIMARY { c_white_h } else { c_white },
                None,
            );
            draw_text(
                mem,
                f_btn,
                c_ink,
                "Close",
                p_r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.hits.push(HitRect {
                id: HIT_PRIMARY,
                r: p_r,
            });
        }
    }

    for f in [f_meta_b, f_meta, f_h1, f_sub, f_lbl, f_btn, f_chk] {
        DeleteObject(f as _);
    }

    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp as _);
    DeleteDC(mem);
    EndPaint(st.hwnd, &ps);
}

unsafe fn drain_worker() {
    loop {
        let next = worker_q().lock().ok().and_then(|mut q| q.pop_front());
        let Some(ev) = next else { break };
        UI.with(|c| {
            if let Some(st) = c.borrow_mut().as_mut() {
                match ev {
                    WorkerEvent::Progress(step, pct) => {
                        st.prog_step = step;
                        st.prog_pct = pct;
                    }
                    WorkerEvent::Done(is_uninst, dir) => {
                        st.busy = false;
                        st.dir = PathBuf::from(dir);
                        st.screen = if is_uninst {
                            Screen::DoneUninstall
                        } else {
                            Screen::DoneInstall
                        };
                    }
                    WorkerEvent::Running => {
                        st.busy = false;
                        st.screen = Screen::Form;
                        InvalidateRect(st.hwnd, null(), 0);
                        MessageBoxW(
                            st.hwnd,
                            w!("Close all VESPER windows first (check the system tray icon -> Exit), then try again."),
                            w!("VESPER is running"),
                            MB_OK | MB_ICONWARNING,
                        );
                    }
                    WorkerEvent::Error(msg) => {
                        st.busy = false;
                        st.screen = Screen::Form;
                        InvalidateRect(st.hwnd, null(), 0);
                        let w = wide(&msg);
                        MessageBoxW(st.hwnd, w.as_ptr(), w!("VESPER Setup"), MB_OK | MB_ICONERROR);
                    }
                }
                InvalidateRect(st.hwnd, null(), 0);
            }
        });
    }
}

unsafe fn handle_click(id: u32) {
    UI.with(|c| {
        if let Some(st) = c.borrow_mut().as_mut() {
            match (st.screen, id) {
                (Screen::Form, HIT_BROWSE) => {
                    if let Some(chosen) = pick_folder(st.hwnd) {
                        st.dir = PathBuf::from(chosen);
                        st.mode = detect_mode(&st.dir);
                    }
                }
                (Screen::Form, HIT_CHK_START) => st.start = !st.start,
                (Screen::Form, HIT_CHK_DESK) => st.desktop = !st.desktop,
                (Screen::Form, HIT_CHK_AUTO) => st.autostart = !st.autostart,
                (Screen::Form, HIT_PRIMARY) if !st.busy => {
                    st.busy = true;
                    st.screen = Screen::Progress;
                    let (pt, ds) = match st.mode {
                        InstallMode::Update => (
                            "Updating VESPER",
                            format!("VESPER updated to {VERSION}. Your profile is preserved."),
                        ),
                        InstallMode::Repair => (
                            "Repairing files",
                            "VESPER files have been repaired. Your profile is preserved.".into(),
                        ),
                        InstallMode::Install => (
                            "Installing VESPER",
                            format!("VESPER {VERSION} is installed. You can launch the browser now."),
                        ),
                    };
                    st.prog_title = pt.into();
                    st.done_sub = ds;
                    st.prog_step = "Preparing…".into();
                    st.prog_pct = 5;
                    let dir = st.dir.clone();
                    let (start, desk, auto) = (st.start, st.desktop, st.autostart);
                    thread::spawn(move || {
                        let res = do_install(dir.clone(), start, desk, auto, true, None, |s, p| {
                            send_worker(WorkerEvent::Progress(s.into(), p));
                            if p >= 100 {
                                thread::sleep(Duration::from_millis(420));
                            }
                        });
                        match res {
                            Ok(()) => send_worker(WorkerEvent::Done(
                                false,
                                dir.to_string_lossy().into_owned(),
                            )),
                            Err(e) if e == "__RUNNING__" => send_worker(WorkerEvent::Running),
                            Err(e) => send_worker(WorkerEvent::Error(e)),
                        }
                    });
                }
                (Screen::Form, HIT_SECONDARY) if st.mode != InstallMode::Install && !st.busy => {
                    let ans = MessageBoxW(
                        st.hwnd,
                        w!("Uninstall VESPER and remove shortcuts? Bookmarks, history and settings will remain on this PC."),
                        w!("VESPER — Uninstall"),
                        MB_YESNO | MB_ICONQUESTION,
                    );
                    if ans == IDYES {
                        st.busy = true;
                        st.screen = Screen::Progress;
                        st.prog_title = "Uninstalling VESPER".into();
                        st.prog_step = "Removing shortcuts…".into();
                        st.prog_pct = 15;
                        let dir = st.dir.clone();
                        thread::spawn(move || {
                            let res = do_uninstall(dir.clone(), true, |s, p| {
                                send_worker(WorkerEvent::Progress(s.into(), p));
                                thread::sleep(Duration::from_millis(if p >= 100 { 420 } else { 80 }));
                            });
                            match res {
                                Ok(()) => send_worker(WorkerEvent::Done(
                                    true,
                                    dir.to_string_lossy().into_owned(),
                                )),
                                Err(e) if e == "__RUNNING__" => send_worker(WorkerEvent::Running),
                                Err(e) => send_worker(WorkerEvent::Error(e)),
                            }
                        });
                    }
                }
                (Screen::DoneInstall, HIT_PRIMARY) => {
                    let exe = st.dir.join("VesperCEF.exe");
                    let _ = Command::new(&exe).current_dir(&st.dir).spawn();
                    DestroyWindow(st.hwnd);
                    return;
                }
                (Screen::DoneInstall, HIT_SECONDARY) | (Screen::DoneUninstall, HIT_PRIMARY) => {
                    DestroyWindow(st.hwnd);
                    return;
                }
                _ => return,
            }
            InvalidateRect(st.hwnd, null(), 0);
        }
    });
}

unsafe extern "system" fn wnd_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            UI.with(|c| {
                if let Some(st) = c.borrow_mut().as_mut() {
                    paint(st);
                }
            });
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            let x = (lp as i16) as i32;
            let y = ((lp >> 16) as i16) as i32;
            UI.with(|c| {
                if let Some(st) = c.borrow_mut().as_mut() {
                    let hit = st
                        .hits
                        .iter()
                        .find(|hr| pt_in(&hr.r, x, y))
                        .map(|hr| hr.id)
                        .unwrap_or(0);
                    if hit != st.hover {
                        st.hover = hit;
                        InvalidateRect(h, null(), 0);
                    }
                    SetCursor(LoadCursorW(
                        null_mut(),
                        if hit != 0 { IDC_HAND } else { IDC_ARROW },
                    ));
                }
            });
            return 0;
        }
        WM_LBUTTONUP => {
            let x = (lp as i16) as i32;
            let y = ((lp >> 16) as i16) as i32;
            let hit = UI.with(|c| {
                c.borrow()
                    .as_ref()
                    .and_then(|st| st.hits.iter().find(|hr| pt_in(&hr.r, x, y)).map(|hr| hr.id))
                    .unwrap_or(0)
            });
            if hit != 0 {
                handle_click(hit);
            }
            return 0;
        }
        x if x == WM_APP + 1 => {
            drain_worker();
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, msg, wp, lp)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 3 && args[1] == "--test-install" {
        let local_payload = if args.len() >= 5 && args[3] == "--payload" {
            Some(PathBuf::from(&args[4]))
        } else {
            None
        };
        if let Err(e) = do_install(
            PathBuf::from(&args[2]),
            false,
            false,
            false,
            false,
            local_payload,
            |_, _| {},
        ) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if args.len() >= 3 && args[1] == "--test-uninstall" {
        if let Err(e) = do_uninstall(PathBuf::from(&args[2]), false, |_, _| {}) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let mut gp_token = 0usize;
        let gp_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        GdiplusStartup(&mut gp_token, &gp_in, null_mut());

        let mut art: *mut GpBitmap = null_mut();
        if let Some(stream) = SHCreateMemStream(Some(IMG_MIST)) {
            let raw_stream: *mut std::ffi::c_void = std::mem::transmute_copy(&stream);
            let _ = GdipCreateBitmapFromStream(raw_stream as _, &mut art);
        }

        let inst = GetModuleHandleW(null());
        let cls = w!("VesperCefSetupWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: inst,
            lpszClassName: cls,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(inst, 1 as _),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let dpi = GetDpiForSystem().max(96) as i32;
        let w = sc(780, dpi);
        let h = sc(496, dpi);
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
        DwmSetWindowAttribute(hwnd, 33, &2u32 as *const _ as _, 4);
        MAIN_HWND.store(hwnd as isize, Ordering::Release);

        let dir = default_dir();
        let mode = detect_mode(&dir);
        let is_installed = mode != InstallMode::Install;
        let start = if is_installed {
            start_menu_lnk().is_some_and(|p| p.exists())
        } else {
            true
        };
        let desktop = if is_installed {
            desktop_lnk().is_some_and(|p| p.exists())
        } else {
            true
        };
        let autostart = reg_query_exists(REG_RUN, "Vesper");

        UI.with(|c| {
            *c.borrow_mut() = Some(UiState {
                hwnd,
                dpi,
                screen: Screen::Form,
                mode,
                dir,
                start,
                desktop,
                autostart,
                prog_title: String::new(),
                prog_step: String::new(),
                prog_pct: 0,
                done_sub: format!("VESPER {VERSION} is installed. You can launch the browser now."),
                hover: 0,
                hits: Vec::new(),
                art,
                busy: false,
            });
        });

        ShowWindow(hwnd, SW_SHOW);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !art.is_null() {
            GdipDisposeImage(art as _);
        }
        GdiplusShutdown(gp_token);
        CoUninitialize();
    }
}
