use super::*;
use webview2_com::*;
use windows::core::{Interface, Result, PCWSTR, PWSTR};
const DOCUMENT: &str = "https://shell.vesper.invalid/index.html";
pub struct Shell {
    pub c: ICoreWebView2Controller,
    pub core: ICoreWebView2,
}
impl Drop for Shell {
    fn drop(&mut self) {
        unsafe {
            let _ = self.c.Close();
        }
    }
}
impl Shell {
    pub unsafe fn init(c: ICoreWebView2Controller, root: &std::path::Path) -> Result<Self> {
        let core = c.CoreWebView2()?;
        let settings = core.Settings()?;
        settings.SetAreHostObjectsAllowed(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetIsWebMessageEnabled(true)?;
        settings
            .cast::<ICoreWebView2Settings3>()?
            .SetAreBrowserAcceleratorKeysEnabled(false)?;
        let s = settings.cast::<ICoreWebView2Settings4>()?;
        s.SetIsGeneralAutofillEnabled(false)?;
        s.SetIsPasswordAutosaveEnabled(false)?;
        c.cast::<ICoreWebView2Controller4>()?
            .SetAllowExternalDrop(false)?;
        let map = core.cast::<ICoreWebView2_3>()?;
        let assets = std::env::current_exe().unwrap().with_file_name("images");
        for (domain, path) in [
            ("builtin.vesper.invalid", assets),
            ("local.vesper.invalid", root.join("images")),
        ] {
            map.SetVirtualHostNameToFolderMapping(
                PCWSTR(wide(domain).as_ptr()),
                PCWSTR(wide(&path.to_string_lossy()).as_ptr()),
                COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
            )?;
        }
        // Only the first in-memory document gets a native command bridge.
        let mut token = 0;
        // NavigateToString can report a data: URI to NavigationStarting. Serve the
        // embedded document at one fixed URL so navigation and IPC agree.
        let env = core.cast::<ICoreWebView2_2>()?.Environment()?;
        let uri = wide(DOCUMENT);
        core.AddWebResourceRequestedFilter(
            PCWSTR(uri.as_ptr()),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
        )?;
        let served = std::rc::Rc::new(std::cell::Cell::new(false));
        let sent = served.clone();
        core.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move |_,args|{
            if let Some(a)=args{
                let mut s=PWSTR::null();
                a.Request()?.Uri(&mut s)?;
                if take_pwstr(s)==DOCUMENT && !sent.get(){
                    let html=include_str!("../ui/index.html")
                       .replace("/*STYLE*/",include_str!("../ui/style.css"))
                       .replace("/*SCRIPT*/",include_str!("../ui/view.js"));
                    let stream=windows::Win32::UI::Shell::SHCreateMemStream(Some(html.as_bytes()))
                        .ok_or_else(windows::core::Error::from_thread)?;
                    let response=env.CreateWebResourceResponse(&stream,200,windows::core::w!("OK"),
                        windows::core::w!("Content-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff"))?;
                    a.SetResponse(&response)?;
                    sent.set(true);
                }
            } Ok(())
        })),&mut token)?;
        let mut initial = true;
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, arg| {
                if let Some(a) = arg {
                    let mut s = PWSTR::null();
                    a.Uri(&mut s)?;
                    let uri = take_pwstr(s);
                    if !initial || uri != DOCUMENT {
                        a.SetCancel(true)?;
                    }
                    initial = false;
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, arg| {
                if let Some(a) = arg {
                    a.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_, arg| {
                if let Some(a) = arg {
                    let mut s = PWSTR::null();
                    a.Source(&mut s)?;
                    if take_pwstr(s) != DOCUMENT || !served.get() {
                        return Ok(());
                    }
                    a.WebMessageAsJson(&mut s)?;
                    let raw = take_pwstr(s);
                    if raw.len() <= 650000 {
                        if let Ok(v) = serde_json::from_str(&raw) {
                            send(Event::Ui(v))
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(|_, arg| {
                if let Some(a) = arg {
                    let mut k = COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED;
                    a.ProcessFailedKind(&mut k)?;
                    if k == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                        || k == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    {
                        send(Event::Notice("The interface stopped. Restart Vesper Rust."));
                        send(Event::Exit);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        core.Navigate(PCWSTR(uri.as_ptr()))?;
        Ok(Self { c, core })
    }
    pub unsafe fn post(&self, msg: Value) {
        let _ = self
            .core
            .PostWebMessageAsJson(PCWSTR(wide(&msg.to_string()).as_ptr()));
    }
    pub unsafe fn focus(&self) {
        if !cfg!(feature = "bench") {
            let _ = self
                .c
                .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
}
pub unsafe fn choose_image(h: HWND, root: &std::path::Path) -> std::io::Result<Option<String>> {
    use std::{
        fs,
        io::{Error, ErrorKind},
    };
    use windows_sys::Win32::{Graphics::GdiPlus::*, UI::Controls::Dialogs::*};
    let mut path = vec![0u16; 32768];
    let filter = wide("Wallpaper images\0*.jpg;*.jpeg;*.png;*.gif\0\0");
    let mut dialog = OPENFILENAMEW::default();
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as _;
    dialog.hwndOwner = h;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrFile = path.as_mut_ptr();
    dialog.nMaxFile = path.len() as _;
    dialog.Flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut dialog) == 0 {
        return std::result::Result::Ok(None);
    }
    let src = PathBuf::from(String::from_utf16_lossy(
        &path[..path.iter().position(|c| *c == 0).unwrap()],
    ));
    let ext = src
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpeg" | "jpg" | "gif")
        || fs::metadata(&src)?.len() > 64 * 1024 * 1024
    {
        return Err(ErrorKind::InvalidData.into());
    }
    let bytes = fs::read(&src)?;
    let ok = match ext.as_str() {
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "gif" => bytes.starts_with(b"GIF89a") || bytes.starts_with(b"GIF87a"),
        _ => bytes.starts_with(b"\xff\xd8\xff"),
    };
    if !ok {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut token = 0;
    let params = GdiplusStartupInput {
        GdiplusVersion: 1,
        ..Default::default()
    };
    if GdiplusStartup(&mut token, &params, null_mut()) != 0 {
        return Err(Error::other("GDI+"));
    }
    let mut img = null_mut();
    let mut w = 0;
    let mut height = 0;
    if GdipLoadImageFromFile(path.as_ptr(), &mut img) == 0 {
        GdipGetImageWidth(img, &mut w);
        GdipGetImageHeight(img, &mut height);
        GdipDisposeImage(img);
    }
    GdiplusShutdown(token);
    let pixels = w as u64 * height as u64;
    if pixels == 0 || pixels > if ext == "gif" { 24000000 } else { 120000000 } {
        return Err(ErrorKind::InvalidData.into());
    }
    let dir = root.join("images");
    let tmp = dir.join("import.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, dir.join(format!("custom.{ext}")))?;
    std::result::Result::Ok(Some(ext))
}
