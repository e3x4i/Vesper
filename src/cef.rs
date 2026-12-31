use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

pub type VesperCefCallback = extern "C" fn(tab_id: u64, kind: c_int, text: *const c_char);
pub type VesperPolicyCallback = extern "C" fn(tab_id: u64, kind: c_int, text: *const c_char) -> c_int;
pub type VesperKeyCallback = extern "C" fn(tab_id: u64, vk: c_int, modifiers: u32) -> c_int;

extern "C" {
    pub fn vesper_cef_set_shell_assets(
        html: *const c_char,
        html_len: usize,
        script: *const c_char,
        script_len: usize,
        builtin_dir: *const c_char,
        local_dir: *const c_char,
    );
    pub fn vesper_cef_execute_process(h_instance: *mut c_void, sandbox_info: *mut c_void) -> c_int;
    pub fn vesper_cef_init(
        h_instance: *mut c_void,
        cache_dir: *const c_char,
        sandbox_info: *mut c_void,
        cb: VesperCefCallback,
        policy_cb: VesperPolicyCallback,
        key_cb: VesperKeyCallback,
    ) -> c_int;
    pub fn vesper_cef_create_tab(
        tab_id: u64,
        is_shell: c_int,
        parent_hwnd: *mut c_void,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        url_utf8: *const c_char,
    ) -> c_int;
    pub fn vesper_cef_navigate(tab_id: u64, url_utf8: *const c_char);
    pub fn vesper_cef_exec_js(tab_id: u64, js_utf8: *const c_char);
    pub fn vesper_cef_resize(
        tab_id: u64,
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
        visible: c_int,
    );
    pub fn vesper_cef_set_shell_hole(
        full_w: c_int,
        full_h: c_int,
        hx: c_int,
        hy: c_int,
        hw: c_int,
        hh: c_int,
        enable: c_int,
    );
    pub fn vesper_cef_focus(tab_id: u64);
    pub fn vesper_cef_close_tab(tab_id: u64);
    pub fn vesper_cef_nav_cmd(tab_id: u64, cmd: c_int);
    pub fn vesper_cef_set_muted(tab_id: u64, muted: c_int);
    pub fn vesper_cef_set_zoom(tab_id: u64, delta: f64, reset: c_int);
    pub fn vesper_cef_find(tab_id: u64, text_utf8: *const c_char, forward: c_int, find_next: c_int);
    pub fn vesper_cef_stop_find(tab_id: u64);
    pub fn vesper_cef_clear_cookies();
    pub fn vesper_cef_download_cmd(dl_id: u32, cmd: c_int);
    pub fn vesper_cef_open_count() -> c_int;
    pub fn vesper_cef_close_all();
    pub fn vesper_cef_do_work();
    pub fn vesper_cef_run_loop();
    pub fn vesper_cef_quit_loop();
    pub fn vesper_cef_shutdown();
}

pub fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_else(|_| CString::new("").unwrap())
}

pub fn is_site(s: &str) -> bool {
    s.len() <= 8192
        && !crate::security::has_bidi(s)
        && url::Url::parse(s).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.has_host()
                && u.username().is_empty()
                && u.password().is_none()
        })
}

pub fn resolve(s: &str, engine: u8, search: bool) -> Option<String> {
    let s = s.trim();
    if s.is_empty()
        || s.len() > 8192
        || s.chars().any(char::is_control)
        || crate::security::has_bidi(s)
    {
        return None;
    }
    if is_site(s) {
        if crate::security::https_only() {
            if let Some(upgraded) = crate::security::upgrade_https(s) {
                return Some(upgraded);
            }
        }
        return Some(url::Url::parse(s).ok()?.to_string());
    }
    if s.contains("://") || s.contains('\\') {
        return None;
    }
    let host = s.split(['/', '?', '#']).next()?;
    let name = host.split(':').next()?.to_ascii_lowercase();
    let local = name == "localhost"
        || name
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
        || host == "[::1]"
        || host.starts_with("[::1]:");
    let op = host.contains(':')
        && matches!(
            name.as_str(),
            "site"
                | "filetype"
                | "inurl"
                | "intitle"
                | "intext"
                | "allinurl"
                | "allintitle"
                | "allintext"
                | "related"
                | "define"
                | "before"
                | "after"
                | "ext"
        );
    if !op && !s.contains(char::is_whitespace) && (local || host.contains('.')) {
        let u = format!("{}://{s}", if local { "http" } else { "https" });
        if is_site(&u) {
            return Some(url::Url::parse(&u).ok()?.to_string());
        }
    }
    if !search || (!op && host.contains(':') && !name.contains(' ')) {
        return None;
    }
    let mut u = url::Url::parse(
        [
            "https://www.google.com/search",
            "https://duckduckgo.com/",
            "https://www.bing.com/search",
        ]
        .get(engine as usize)?,
    )
    .ok()?;
    u.query_pairs_mut().append_pair("q", s);
    let v = u.to_string();
    is_site(&v).then_some(v)
}
