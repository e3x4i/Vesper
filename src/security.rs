use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};

const DPAPI_MAGIC: &[u8; 4] = b"VSP1";

#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut c_void) -> *mut c_void;
}

#[repr(C)]
struct CredUiInfoW {
    cb_size: u32,
    hwnd_parent: *mut c_void,
    psz_message_text: *const u16,
    psz_caption_text: *const u16,
    hbm_banner: *mut c_void,
}

#[link(name = "credui")]
extern "system" {
    fn CredUIPromptForWindowsCredentialsW(
        p_ui_info: *const CredUiInfoW,
        dw_auth_error: u32,
        pul_auth_package: *mut u32,
        pv_in_auth_buffer: *const c_void,
        ul_in_auth_buffer_size: u32,
        ppv_out_auth_buffer: *mut *mut c_void,
        pul_out_auth_buffer_size: *mut u32,
        pf_save: *mut i32,
        dw_flags: u32,
    ) -> u32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(pv: *mut c_void);
}

// Runtime security flags read directly from WebView2 callbacks without locks.
static HTTPS_ONLY: AtomicBool = AtomicBool::new(true);
static ADBLOCK: AtomicBool = AtomicBool::new(true);
static TRACKERS: AtomicBool = AtomicBool::new(true);
static SAFE_DOWNLOADS: AtomicBool = AtomicBool::new(true);
static BLOCK_CAMERA: AtomicBool = AtomicBool::new(false);
static BLOCK_MIC: AtomicBool = AtomicBool::new(false);
static BLOCK_GEO: AtomicBool = AtomicBool::new(false);
static BLOCK_NOTIFY: AtomicBool = AtomicBool::new(false);
static TRACKING_LEVEL: AtomicU8 = AtomicU8::new(1);
static ACTIVE_TAB_ID: AtomicU64 = AtomicU64::new(0);

use std::sync::{OnceLock, RwLock};
static HOTKEYS: OnceLock<RwLock<Vec<(u8, i32, &'static str)>>> = OnceLock::new();
static OVERRIDDEN_CMDS: OnceLock<RwLock<Vec<&'static str>>> = OnceLock::new();

fn known_cmd(k: &str) -> Option<&'static str> {
    match k {
        "add" => Some("add"),
        "close" => Some("close"),
        "reopen" => Some("reopen"),
        "incognito" => Some("incognito"),
        "find" => Some("find"),
        "address" => Some("address"),
        "history" => Some("history"),
        "downloads" => Some("downloads"),
        "bookmark" => Some("bookmark"),
        "favorites" => Some("favorites"),
        "bookmarks_bar" => Some("bookmarks_bar"),
        "tabs_search" => Some("tabs_search"),
        "sidebar_compact" => Some("sidebar_compact"),
        "reload" => Some("reload"),
        "hard" => Some("hard"),
        "home" => Some("home"),
        "full" => Some("full"),
        "settings" => Some("settings"),
        "back" => Some("back"),
        "forward" => Some("forward"),
        "next" => Some("next"),
        "prev" => Some("prev"),
        _ => None,
    }
}

fn parse_vk(key: &str) -> Option<i32> {
    let k = key.trim().to_ascii_uppercase();
    if k.len() == 1 {
        let b = k.as_bytes()[0];
        if b.is_ascii_alphanumeric() {
            return Some(b as i32);
        }
        return match b {
            b',' => Some(188),
            b'.' => Some(190),
            b'/' => Some(191),
            b';' => Some(186),
            b'[' => Some(219),
            b']' => Some(221),
            b'-' => Some(189),
            b'=' | b'+' => Some(187),
            _ => None,
        };
    }
    if let Some(rest) = k.strip_prefix('F') {
        if let Ok(n) = rest.parse::<i32>() {
            if (1..=12).contains(&n) {
                return Some(111 + n);
            }
        }
    }
    match k.as_str() {
        "TAB" => Some(9),
        "SPACE" => Some(32),
        "HOME" => Some(36),
        "LEFT" | "ARROWLEFT" => Some(37),
        "UP" | "ARROWUP" => Some(38),
        "RIGHT" | "ARROWRIGHT" => Some(39),
        "DOWN" | "ARROWDOWN" => Some(40),
        "PAGEUP" => Some(33),
        "PAGEDOWN" => Some(34),
        "ESC" | "ESCAPE" => Some(27),
        _ => None,
    }
}

pub fn sync_hotkeys(map: &std::collections::BTreeMap<String, String>) {
    let mut parsed = Vec::new();
    let mut overridden = Vec::new();
    for (cmd_name, combo) in map {
        let Some(cmd) = known_cmd(cmd_name) else { continue };
        let mut mods = 0u8;
        let mut vk = None;
        for part in combo.split('+') {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => mods |= 1,
                "shift" => mods |= 2,
                "alt" => mods |= 4,
                other => vk = parse_vk(other),
            }
        }
        if let Some(code) = vk {
            parsed.push((mods, code, cmd));
            overridden.push(cmd);
        }
    }
    if let Ok(mut w) = HOTKEYS.get_or_init(|| RwLock::new(Vec::new())).write() {
        *w = parsed;
    }
    if let Ok(mut w) = OVERRIDDEN_CMDS.get_or_init(|| RwLock::new(Vec::new())).write() {
        *w = overridden;
    }
}

pub fn match_custom_hotkey(ctrl: bool, shift: bool, alt: bool, vk: i32) -> Option<&'static str> {
    let mods = (ctrl as u8) | ((shift as u8) << 1) | ((alt as u8) << 2);
    let r = HOTKEYS.get()?.read().ok()?;
    r.iter().find(|&&(m, k, _)| m == mods && k == vk).map(|&(_, _, c)| c)
}

pub fn is_hotkey_overridden(cmd: &str) -> bool {
    OVERRIDDEN_CMDS
        .get()
        .and_then(|l| l.read().ok())
        .is_some_and(|v| v.contains(&cmd))
}

pub fn sync_flags(o: &crate::profile::Options) {
    HTTPS_ONLY.store(o.https_only, Ordering::Relaxed);
    ADBLOCK.store(o.adblock, Ordering::Relaxed);
    TRACKERS.store(o.trackers, Ordering::Relaxed);
    SAFE_DOWNLOADS.store(o.safe_downloads, Ordering::Relaxed);
    BLOCK_CAMERA.store(o.block_camera, Ordering::Relaxed);
    BLOCK_MIC.store(o.block_mic, Ordering::Relaxed);
    BLOCK_GEO.store(o.block_geo, Ordering::Relaxed);
    BLOCK_NOTIFY.store(o.block_notify, Ordering::Relaxed);
    TRACKING_LEVEL.store(o.tracking_level, Ordering::Relaxed);
    sync_hotkeys(&o.hotkeys);
}

pub fn set_active_tab(id: u64) {
    ACTIVE_TAB_ID.store(id, Ordering::Relaxed);
}

pub fn active_tab() -> u64 {
    ACTIVE_TAB_ID.load(Ordering::Relaxed)
}

pub fn https_only() -> bool {
    HTTPS_ONLY.load(Ordering::Relaxed)
}
pub fn adblock() -> bool {
    ADBLOCK.load(Ordering::Relaxed)
}
pub fn trackers() -> bool {
    TRACKERS.load(Ordering::Relaxed)
}
pub fn safe_downloads() -> bool {
    SAFE_DOWNLOADS.load(Ordering::Relaxed)
}
pub fn block_camera() -> bool {
    BLOCK_CAMERA.load(Ordering::Relaxed)
}
pub fn block_mic() -> bool {
    BLOCK_MIC.load(Ordering::Relaxed)
}
pub fn block_geo() -> bool {
    BLOCK_GEO.load(Ordering::Relaxed)
}
pub fn block_notify() -> bool {
    BLOCK_NOTIFY.load(Ordering::Relaxed)
}
pub fn tracking_level() -> u8 {
    TRACKING_LEVEL.load(Ordering::Relaxed)
}

/// Rejects invisible BiDi override/isolate characters used for URL spoofing.
pub fn has_bidi(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{061C}'
        )
    })
}

pub fn is_loopback_host(host: &str) -> bool {
    let h = host.trim_matches(['[', ']']).to_ascii_lowercase();
    h == "localhost" || h.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Upgrades http:// URLs to https:// when HTTPS-Only is enabled, except loopback addresses.
pub fn upgrade_https(raw: &str) -> Option<String> {
    let mut u = url::Url::parse(raw).ok()?;
    if u.scheme() != "http" {
        return None;
    }
    let host = u.host_str()?;
    if is_loopback_host(host) {
        return None;
    }
    u.set_scheme("https").ok()?;
    Some(u.to_string())
}

const AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "adnxs.com",
    "adsrvr.org",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "amazon-adsystem.com",
    "moatads.com",
    "adform.net",
    "smartadserver.com",
    "casalemedia.com",
    "sharethrough.com",
    "mgid.com",
    "popads.net",
    "propellerads.com",
    "adsterra.com",
    "revcontent.com",
    "yieldmo.com",
    "33across.com",
    "bidswitch.net",
    "media.net",
    "adroll.com",
    "teads.tv",
    "spotxchange.com",
    "ads.yahoo.com",
    "advertising.com",
    "adcolony.com",
];

const TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "connect.facebook.net",
    "mc.yandex.ru",
    "mc.yandex.com",
    "hotjar.com",
    "hotjar.io",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "clarity.ms",
    "scorecardresearch.com",
    "quantserve.com",
    "newrelic.com",
    "nr-data.net",
    "sentry.io",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "heapanalytics.com",
    "hs-analytics.net",
    "bat.bing.com",
    "analytics.tiktok.com",
    "ads-twitter.com",
    "pixel.wp.com",
    "stats.wp.com",
    "chartbeat.com",
    "parsely.com",
    "bugsnag.com",
    "kissmetrics.com",
    "omtrdc.net",
    "demdex.net",
    "branch.io",
    "appsflyer.com",
];

fn host_matches(host: &str, list: &[&str]) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    list.iter().any(|&d| {
        h == d || h.strip_suffix(d).is_some_and(|prefix| prefix.ends_with('.'))
    })
}

const STRICT_TRACKER_DOMAINS: &[&str] = &[
    "facebook.com",
    "doubleverify.com",
    "iasds01.com",
    "adsafeprotected.com",
    "bluekai.com",
    "krxd.net",
    "rlcdn.com",
    "tapad.com",
    "exelator.com",
    "eyeota.net",
    "liadm.com",
    "id5-sync.com",
    "pippio.com",
    "crwdcntrl.net",
];

pub fn should_block_subresource(uri: &str) -> bool {
    let ads = adblock();
    let trk = trackers();
    let strict = tracking_level() >= 2;
    if !ads && !trk && !strict {
        return false;
    }
    let Ok(u) = url::Url::parse(uri) else {
        return false;
    };
    let Some(host) = u.host_str() else {
        return false;
    };
    (ads && host_matches(host, AD_DOMAINS))
        || (trk && host_matches(host, TRACKER_DOMAINS))
        || (trk && strict && host_matches(host, STRICT_TRACKER_DOMAINS))
}

pub fn is_risky_download(path_or_url: &str) -> bool {
    let base = path_or_url
        .split(['?', '#'])
        .next()
        .unwrap_or(path_or_url)
        .to_ascii_lowercase();
    const RISKY: &[&str] = &[
        ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".vbe", ".scr", ".pif", ".com", ".hta",
        ".js", ".jse", ".wsf", ".wsh", ".reg", ".cpl", ".msc", ".jar", ".lnk",
    ];
    RISKY.iter().any(|ext| base.ends_with(ext))
}

/// Encrypts bytes with Windows DPAPI (current user scope) and prepends the VSP1 header.
pub fn protect_bytes(plain: &[u8]) -> Option<Vec<u8>> {
    let input = DataBlob {
        cb_data: plain.len() as u32,
        pb_data: plain.as_ptr() as *mut u8,
    };
    let mut output = DataBlob {
        cb_data: 0,
        pb_data: null_mut(),
    };
    let desc = crate::native::wide("VesperProfile");
    // CRYPTPROTECT_UI_FORBIDDEN = 0x1
    let ok = unsafe {
        CryptProtectData(
            &input,
            desc.as_ptr(),
            null(),
            null_mut(),
            null_mut(),
            0x1,
            &mut output,
        )
    };
    if ok == 0 || output.pb_data.is_null() {
        return None;
    }
    let mut out = Vec::with_capacity(4 + output.cb_data as usize);
    out.extend_from_slice(DPAPI_MAGIC);
    unsafe {
        out.extend_from_slice(std::slice::from_raw_parts(
            output.pb_data,
            output.cb_data as usize,
        ));
        LocalFree(output.pb_data as *mut c_void);
    }
    Some(out)
}

/// Decrypts VSP1-prefixed DPAPI bytes; returns None if not encrypted or decryption fails.
pub fn unprotect_bytes(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() <= 4 || &data[..4] != DPAPI_MAGIC {
        return None;
    }
    let cipher = &data[4..];
    let input = DataBlob {
        cb_data: cipher.len() as u32,
        pb_data: cipher.as_ptr() as *mut u8,
    };
    let mut output = DataBlob {
        cb_data: 0,
        pb_data: null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            null_mut(),
            null(),
            null_mut(),
            null_mut(),
            0x1,
            &mut output,
        )
    };
    if ok == 0 || output.pb_data.is_null() {
        return None;
    }
    let plain = unsafe {
        let v = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
        LocalFree(output.pb_data as *mut c_void);
        v
    };
    Some(plain)
}

/// Prompts native Windows Hello ("Making sure it's you" — PIN, fingerprint, face, or Windows password)
/// via WinRT `IUserConsentVerifierInterop::RequestVerificationForWindowAsync`, matching Chrome/Edge.
/// Falls back to CredUI for the current Windows user if WinRT UserConsentVerifier is unavailable.
pub unsafe fn verify_windows_hello(owner: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows::{
        core::{factory, HSTRING},
        Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier},
        Win32::{
            Foundation::HWND as WinHwnd,
            System::{
                Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED},
                WinRT::IUserConsentVerifierInterop,
            },
        },
    };

    let hwnd_raw = owner as isize;
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done_bg = done.clone();
    let handle = std::thread::spawn(move || -> Option<bool> {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let res = (|| -> windows::core::Result<UserConsentVerificationResult> {
            let interop: IUserConsentVerifierInterop = factory::<UserConsentVerifier, _>()?;
            let msg = HSTRING::from("VESPER is trying to unlock your saved passwords.");
            let op: windows_future::IAsyncOperation<UserConsentVerificationResult> =
                interop.RequestVerificationForWindowAsync(WinHwnd(hwnd_raw as *mut c_void), &msg)?;
            op.join()
        })();
        CoUninitialize();
        done_bg.store(true, Ordering::Release);
        match res {
            Ok(UserConsentVerificationResult::Verified) => Some(true),
            Ok(
                UserConsentVerificationResult::DeviceNotPresent
                | UserConsentVerificationResult::NotConfiguredForUser
                | UserConsentVerificationResult::DisabledByPolicy,
            ) => None, // fall back to CredUI
            Ok(_) => Some(false), // Canceled / RetriesExhausted / Busy
            Err(_) => None,
        }
    });

    // Pump Windows messages on the UI thread while Windows Hello modal is displayed
    // so the browser window stays responsive and paints cleanly behind the prompt.
    while !done.load(Ordering::Acquire) {
        let mut msg: windows_sys::Win32::UI::WindowsAndMessaging::MSG = std::mem::zeroed();
        while windows_sys::Win32::UI::WindowsAndMessaging::PeekMessageW(
            &mut msg,
            null_mut(),
            0,
            0,
            windows_sys::Win32::UI::WindowsAndMessaging::PM_REMOVE,
        ) != 0
        {
            windows_sys::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows_sys::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }
        std::thread::sleep(std::time::Duration::from_millis(12));
    }

    if let Ok(Some(verified)) = handle.join() {
        return verified;
    }

    // Fallback: CredUI for current Windows user only (no generic empty username box)
    let caption = crate::native::wide("VESPER Security");
    let message = crate::native::wide("Verify your identity to unlock VESPER.");
    let info = CredUiInfoW {
        cb_size: std::mem::size_of::<CredUiInfoW>() as u32,
        hwnd_parent: owner as *mut c_void,
        psz_message_text: message.as_ptr(),
        psz_caption_text: caption.as_ptr(),
        hbm_banner: null_mut(),
    };
    let mut auth_pkg: u32 = 0;
    let mut out_buf: *mut c_void = null_mut();
    let mut out_size: u32 = 0;
    let mut save: i32 = 0;
    // CREDUIWIN_ENUMERATE_CURRENT_USER (0x200)
    let res = CredUIPromptForWindowsCredentialsW(
        &info,
        0,
        &mut auth_pkg,
        null(),
        0,
        &mut out_buf,
        &mut out_size,
        &mut save,
        0x200,
    );
    if !out_buf.is_null() {
        std::ptr::write_bytes(out_buf as *mut u8, 0, out_size as usize);
        CoTaskMemFree(out_buf);
    }
    res == 0
}
