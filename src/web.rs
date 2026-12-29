use super::*;
use webview2_com::*;
use windows::core::{Interface, Result, BOOL, PCWSTR, PWSTR};

pub fn is_site(s: &str) -> bool {
    url::Url::parse(s).is_ok_and(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.username().is_empty()
            && u.password().is_none()
    })
}

pub fn resolve(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.chars().any(char::is_control) {
        return None;
    }
    if is_site(s) {
        return Some(url::Url::parse(s).ok()?.to_string());
    }
    if !s.contains(char::is_whitespace) {
        let host = s.split(['/', '?', '#']).next()?;
        if (host.contains('.') || host.starts_with("localhost") || host.starts_with('['))
            && !host.contains('@')
            && !s.contains("://")
        {
            let u = format!("https://{s}");
            if is_site(&u) {
                return Some(url::Url::parse(&u).ok()?.to_string());
            }
        }
        if s.contains(':') || s.contains('\\') || s.contains('@') {
            return None;
        }
    }
    if s.split_once(':').is_some_and(|(p, _)| !p.contains(' ')) {
        return None;
    }
    let mut u = url::Url::parse("https://www.google.com/search").ok()?;
    u.query_pairs_mut().append_pair("q", s);
    Some(u.to_string())
}

pub unsafe fn start(folder: &std::path::Path) -> Result<()> {
    let p = wide(&folder.to_string_lossy());
    CreateCoreWebView2EnvironmentWithOptions(
        PCWSTR::null(),
        PCWSTR(p.as_ptr()),
        None,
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
        let mut token = 0;
        w.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut s = PWSTR::null();
                    a.Uri(&mut s)?;
                    let uri = take_pwstr(s);
                    if !is_site(&uri) {
                        a.SetCancel(true)?;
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
        w.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut n = 0;
                    a.NavigationId(&mut n)?;
                    send(Event::End(id, n));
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
            &PermissionRequestedEventHandler::create(Box::new(|_, a| {
                if let Some(a) = a {
                    a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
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
            &DownloadStartingEventHandler::create(Box::new(|_, a| {
                if let Some(a) = a {
                    a.SetCancel(true)?;
                    send(Event::Notice("Downloads are disabled in this preview."));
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
                            send(Event::Popup(id, url));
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
                        if let Some(cmd) = shortcut(vk) {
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
