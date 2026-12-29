use super::*;
use webview2_com::*;
use windows::core::{Interface, Result, BOOL, PCWSTR, PWSTR};

pub fn is_site(s: &str) -> bool {
    s.len() <= 8192
        && !security::has_bidi(s)
        && url::Url::parse(s).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.has_host()
                && u.username().is_empty()
                && u.password().is_none()
        })
}

pub fn resolve(s: &str, engine: u8, search: bool) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > 8192 || s.chars().any(char::is_control) || security::has_bidi(s) {
        return None;
    }
    if is_site(s) {
        if security::https_only() {
            if let Some(upgraded) = security::upgrade_https(s) {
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
pub struct Popup {
    pub args: ICoreWebView2NewWindowRequestedEventArgs,
    pub wait: ICoreWebView2Deferral,
}
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            let _ = self.wait.Complete();
        }
    }
}
pub unsafe fn start(folder: &std::path::Path) -> Result<()> {
    let p = wide(&folder.to_string_lossy());
    let options = CoreWebView2EnvironmentOptions::default();
    options.set_language("en-US".into());
    let opts: ICoreWebView2EnvironmentOptions = options.into();
    CreateCoreWebView2EnvironmentWithOptions(
        PCWSTR::null(),
        PCWSTR(p.as_ptr()),
        &opts,
        &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|hr, env| {
            send(Event::Environment(if hr.is_ok() { env } else { None }));
            Ok(())
        })),
    )
}
pub unsafe fn create(e: &ICoreWebView2Environment, h: HWND, id: u64) -> Result<()> {
    e.CreateCoreWebView2Controller(
        windows::Win32::Foundation::HWND(h),
        &CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr, c| {
            send(Event::Ready(id, if hr.is_ok() { c } else { None }));
            Ok(())
        })),
    )
}
pub unsafe fn apply_tracking_level(w: &ICoreWebView2) {
    if let Ok(w13) = w.cast::<ICoreWebView2_13>() {
        if let Ok(profile) = w13.Profile() {
            if let Ok(p3) = profile.cast::<ICoreWebView2Profile3>() {
                let level = match security::tracking_level() {
                    0 => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
                    2 => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
                    _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED,
                };
                let _ = p3.SetPreferredTrackingPreventionLevel(level);
            }
        }
    }
}
pub struct View {
    pub controller: ICoreWebView2Controller,
    pub core: ICoreWebView2,
    suspend: ICoreWebView2_3,
}
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
        }
    }
}
impl View {
    pub unsafe fn init(c: ICoreWebView2Controller, id: u64) -> Result<Self> {
        c.SetIsVisible(false)?;
        let w = c.CoreWebView2()?;
        let settings = w.Settings()?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        let privacy = settings.cast::<ICoreWebView2Settings4>()?;
        privacy.SetIsPasswordAutosaveEnabled(false)?;
        privacy.SetIsGeneralAutofillEnabled(false)?;
        apply_tracking_level(&w);
        let mut token = 0;
        let env = w.cast::<ICoreWebView2_2>()?.Environment()?;
        // Track non-GET document navigations (for Memory Saver) and filter ad/tracker subresources.
        w.AddWebResourceRequestedFilter(windows::core::w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        w.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move|_,arg|{
            if let Some(a)=arg{
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                let _ = a.ResourceContext(&mut ctx);
                let req = a.Request()?;
                if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
                    let mut method=PWSTR::null();req.Method(&mut method)?;
                    if !take_pwstr(method).eq_ignore_ascii_case("GET"){send(Event::NonGet(id))}
                } else {
                    let mut u = PWSTR::null();
                    req.Uri(&mut u)?;
                    if security::should_block_subresource(&take_pwstr(u)) {
                        if let Ok(resp) = env.CreateWebResourceResponse(
                            None,
                            403,
                            windows::core::w!("Blocked"),
                            windows::core::w!(""),
                        ) {
                            let _ = a.SetResponse(&resp);
                        }
                    }
                }
            }
            Ok(())
        })),&mut token)?;
        if let Ok(screen)=w.cast::<ICoreWebView2_27>(){
            screen.add_ScreenCaptureStarting(&ScreenCaptureStartingEventHandler::create(Box::new(move|_,_|{send(Event::Media(id));Ok(())})),&mut token)?;
        }
        if let Ok(notify)=w.cast::<ICoreWebView2_24>(){
            notify.add_NotificationReceived(&NotificationReceivedEventHandler::create(Box::new(move|_,_|{send(Event::Media(id));Ok(())})),&mut token)?;
        }
        let nav_core = w.clone();
        w.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut s = PWSTR::null();
                    a.Uri(&mut s)?;
                    let uri = take_pwstr(s);
                    if !is_site(&uri) {
                        a.SetCancel(true)?;
                    } else if security::https_only() {
                        if let Some(upgraded) = security::upgrade_https(&uri) {
                            a.SetCancel(true)?;
                            let u = wide(&upgraded);
                            let _ = nav_core.Navigate(PCWSTR(u.as_ptr()));
                            return Ok(());
                        }
                        let mut n = 0;
                        a.NavigationId(&mut n)?;
                        send(Event::Start(id, n));
                    } else {
                        let mut n = 0;
                        a.NavigationId(&mut n)?;
                        send(Event::Start(id, n));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_ContentLoading(
            &ContentLoadingEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    let mut n = 0;
                    a.NavigationId(&mut n)?;
                    send(Event::Committed(id, n));
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut n = 0;
                    a.NavigationId(&mut n)?;
                    let mut ok = BOOL::default();
                    a.IsSuccess(&mut ok)?;
                    send(Event::End(id, n, ok.as_bool()));
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Info(id));
                Ok(())
            })),
            &mut token,
        )?;
        w.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Info(id));
                Ok(())
            })),
            &mut token,
        )?;
        w.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    let mut k = COREWEBVIEW2_PERMISSION_KIND::default();
                    a.PermissionKind(&mut k)?;
                    let deny = (k == COREWEBVIEW2_PERMISSION_KIND_CAMERA && security::block_camera())
                        || (k == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE && security::block_mic())
                        || (k == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION && security::block_geo())
                        || (k == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS && security::block_notify());
                    if deny {
                        a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                        if let Ok(a3) = a.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                            let _ = a3.SetSavesInProfile(false);
                        }
                        return Ok(());
                    }
                    if k == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                        || k == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                        || k == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION
                        || k == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS
                        || k == COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE
                    {
                        if let Ok(a3) = a.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                            let _ = a3.SetSavesInProfile(false);
                        }
                        if k != COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION {
                            send(Event::Media(id));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.cast::<ICoreWebView2_18>()?
            .add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, a| {
                    if let Some(a) = a {
                        a.SetCancel(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        w.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    if security::safe_downloads() {
                        if id != security::active_tab() {
                            a.SetCancel(true)?;
                            send(Event::Notice("Background download blocked by Vesper security."));
                            return Ok(());
                        }
                        let mut rp = PWSTR::null();
                        let path = if a.ResultFilePath(&mut rp).is_ok() {
                            take_pwstr(rp)
                        } else {
                            String::new()
                        };
                        let op = a.DownloadOperation()?;
                        let mut uri = PWSTR::null();
                        let url_str = if op.Uri(&mut uri).is_ok() {
                            take_pwstr(uri)
                        } else {
                            String::new()
                        };
                        if security::is_risky_download(&path) || security::is_risky_download(&url_str) {
                            a.SetCancel(true)?;
                            send(Event::Notice(
                                "Risky executable download blocked. You can change this in Settings → Privacy & Security.",
                            ));
                            return Ok(());
                        }
                    }
                    let op = a.DownloadOperation()?;
                    let mut t = 0;
                    op.add_StateChanged(
                        &StateChangedEventHandler::create(Box::new(move |_, _| {
                            send(Event::DownloadUpdate);
                            Ok(())
                        })),
                        &mut t,
                    )?;
                    send(Event::Download(id,op));
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    a.SetHandled(true)?;
                    let mut gesture = BOOL::default();
                    a.IsUserInitiated(&mut gesture)?;
                    if gesture.as_bool() {
                        let mut s = PWSTR::null();
                        a.Uri(&mut s)?;
                        let url = take_pwstr(s);
                        if is_site(&url) {
                            let wait = a.GetDeferral()?;
                            send(Event::Popup(id, url, Popup { args: a, wait }));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED;
                    a.ProcessFailedKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                        || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    {
                        send(Event::Failed(id));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        w.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Info(id));
                Ok(())
            })),
            &mut token,
        )?;
        w.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                send(Event::Close(id));
                Ok(())
            })),
            &mut token,
        )?;
        w.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |src, _| {
                if let Some(src) = src {
                    let mut b = BOOL::default();
                    src.ContainsFullScreenElement(&mut b)?;
                    send(Event::Full(id, b.as_bool()))
                }
                Ok(())
            })),
            &mut token,
        )?;
        let audio = w.cast::<ICoreWebView2_8>()?;
        audio.add_IsDocumentPlayingAudioChanged(
            &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Info(id));
                Ok(())
            })),
            &mut token,
        )?;
        audio.add_IsMutedChanged(
            &IsMutedChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Info(id));
                Ok(())
            })),
            &mut token,
        )?;
        w.cast::<ICoreWebView2_15>()?.add_FaviconChanged(
            &FaviconChangedEventHandler::create(Box::new(move |_, _| {
                send(Event::Icon(id));
                Ok(())
            })),
            &mut token,
        )?;
        c.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, a| {
                if let Some(a) = a {
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                    a.KeyEventKind(&mut kind)?;
                    if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                    {
                        let mut vk = 0;
                        a.VirtualKey(&mut vk)?;
                        if let Some(cmd) = native::key(vk) {
                            a.SetHandled(true)?;
                            send(Event::Command(cmd));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        Ok(Self {
            controller: c,
            suspend: w.cast()?,
            core: w,
        })
    }
    pub unsafe fn navigate(&self, url: &str) -> bool {
        is_site(url) && self.core.Navigate(PCWSTR(wide(url).as_ptr())).is_ok()
    }
    pub unsafe fn info(&self) -> Option<(String, String)> {
        let mut s = PWSTR::null();
        self.core.Source(&mut s).ok()?;
        let url = take_pwstr(s);
        if !is_site(&url) {
            return None;
        }
        let mut t = PWSTR::null();
        self.core.DocumentTitle(&mut t).ok()?;
        Some((url, take_pwstr(t)))
    }
    // Match the stable shell's soft memory hint independently of full suspension.
    pub unsafe fn memory_hint(&self, background: bool) {
        if background && self.active() {
            return;
        }
        if let Ok(core) = self.core.cast::<ICoreWebView2_19>() {
            let level = if background {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            let _ = core.SetMemoryUsageTargetLevel(level);
        }
    }
    pub unsafe fn active(&self) -> bool {
        let mut b = BOOL::default();
        self.core
            .cast::<ICoreWebView2_8>()
            .and_then(|w| w.IsDocumentPlayingAudio(&mut b))
            .is_err()
            || b.as_bool()
    }
    pub unsafe fn sleep(&self, id: u64) -> bool {
        self.suspend
            .TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                move |hr, s| {
                    send(Event::Slept(id, hr.is_ok() && s));
                    Ok(())
                },
            )))
            .is_ok()
    }
    pub unsafe fn asleep(&self) -> bool {
        let mut b = BOOL::default();
        self.suspend.IsSuspended(&mut b).is_ok() && b.as_bool()
    }
    pub unsafe fn resume(&self) {
        let _ = self.suspend.Resume();
    }
    pub unsafe fn focus(&self) {
        let _ = self
            .controller
            .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
    }
}
use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
unsafe fn encode(stream: &IStream, max: usize) -> Option<String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
    let mut bytes = Vec::new();
    let mut b = [0u8; 8192];
    loop {
        let mut n = 0;
        stream
            .Read(b.as_mut_ptr() as _, b.len() as u32, Some(&mut n))
            .ok()
            .ok()?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&b[..n as usize]);
        if bytes.len() > max {
            return None;
        }
    }
    Some(STANDARD.encode(&bytes))
}
impl View {
    pub unsafe fn icon(&self, id: u64, nav: u64) -> Result<()> {
        self.core.cast::<ICoreWebView2_15>()?.GetFavicon(
            COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
            &GetFaviconCompletedHandler::create(Box::new(move |hr, stream| {
                if hr.is_ok() {
                    if let Some(icon) = stream.and_then(|s| encode(&s, 65536)) {
                        send(Event::IconData(id, nav, icon))
                    }
                }
                Ok(())
            })),
        )
    }
    pub unsafe fn preview(&self, ticket: u64) -> bool {
        let Some(stream) = windows::Win32::UI::Shell::SHCreateMemStream(None) else {
            return false;
        };
        let copy = stream.clone();
        self.core
            .CapturePreview(
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG,
                &stream,
                &CapturePreviewCompletedHandler::create(Box::new(move |hr| {
                    send(Event::Preview(
                        ticket,
                        hr.ok()
                            .and_then(|_| encode(&copy, 5000000))
                            .unwrap_or_default(),
                    ));
                    Ok(())
                })),
            )
            .is_ok()
    }
    pub unsafe fn color(&self, theme: u8) {
        if let Ok(p) = self
            .core
            .cast::<ICoreWebView2_13>()
            .and_then(|c| c.Profile())
        {
            let _ = p.SetPreferredColorScheme(if theme == 2 {
                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
            } else {
                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
            });
        }
    }
    pub unsafe fn state(&self) -> (bool, bool, bool, bool) {
        let mut b = BOOL::default();
        let mut f = b;
        let mut muted = b;
        let _ = self.core.CanGoBack(&mut b);
        let _ = self.core.CanGoForward(&mut f);
        let _ = self
            .core
            .cast::<ICoreWebView2_8>()
            .and_then(|v| v.IsMuted(&mut muted));
        (b.as_bool(), f.as_bool(), self.active(), muted.as_bool())
    }
    pub unsafe fn toggle_mute(&self) {
        if let Ok(v) = self.core.cast::<ICoreWebView2_8>() {
            let _ = v.SetIsMuted(!self.state().3);
        }
    }
    pub unsafe fn downloads(&self) -> Result<()> {
        let v = self.core.cast::<ICoreWebView2_9>()?;
        let mut b = BOOL::default();
        v.IsDefaultDownloadDialogOpen(&mut b)?;
        if b.as_bool() {
            v.CloseDefaultDownloadDialog()
        } else {
            v.OpenDefaultDownloadDialog()
        }
    }
    pub unsafe fn hard_reload(&self) {
        let _ = self.core.CallDevToolsProtocolMethod(
            windows::core::w!("Page.reload"),
            windows::core::w!("{\"ignoreCache\":true}"),
            &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
        );
    }
    pub unsafe fn lifecycle(&self, id: u64, frozen: bool) -> bool {
        let args = if frozen {
            windows::core::w!("{\"state\":\"frozen\"}")
        } else {
            windows::core::w!("{\"state\":\"active\"}")
        };
        self.core
            .CallDevToolsProtocolMethod(
                windows::core::w!("Page.setWebLifecycleState"),
                args,
                &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |hr, _| {
                    if frozen {
                        send(Event::Slept(id, hr.is_ok()))
                    } else if hr.is_err() {
                        send(Event::Notice("Unable to wake page. Reload it to continue."))
                    }
                    Ok(())
                })),
            )
            .is_ok()
    }
}
