use super::windows_pdf::{catch_pdf, hook_frames, hook_pdf, hook_viewer};
use crate::{Msg, Proxy, Source, block, capture::{self, Piece, Sink}, keys, running::{Look, Transfer}, store::Settings, view::Host};
use muda::ContextMenu;
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    rc::Rc,
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Security::{
        Credentials::{KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus},
        Cryptography::CryptographicBuffer,
    },
    Win32::{
        Foundation::{E_ACCESSDENIED, ERROR_SHARING_VIOLATION, HANDLE, HGLOBAL, HWND},
        Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, RGN_DIFF, SetWindowRgn},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
            Ole::CF_UNICODETEXT,
            Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        },
        UI::{
            Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT},
            Shell::ShellExecuteW,
            WindowsAndMessaging::{IDYES, MB_ICONERROR, MB_YESNO, MessageBoxW, SW_SHOWNORMAL},
        },
    },
    core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result, h, w},
};
use zeroize::Zeroizing;
use wry::{
    MemoryUsageLevel, NewWindowOpener, NewWindowResponse, Theme, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows,
};

/// The process model flag lets tabs of the same site share a process. SmartScreen stays on,
/// unlike in wry's defaults. Every view must use the same arguments to share one browser process.
/// No spare process waits for the next site; it costs about 14 MB and saves a fraction of a second.
/// Without the print preview, printing opens the Windows dialog. That needs no extra process, and
/// Enter prints.
const ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,SpareRendererForSitePerProcess --process-per-site --disable-print-preview";

/// Test builds can try other arguments, to measure what they save.
fn arguments() -> String {
    if cfg!(feature = "testing")
        && let Ok(arguments) = std::env::var("INGUN_ARGUMENTS")
    {
        return arguments;
    }
    ARGUMENTS.into()
}

struct Blocking {
    enabled: bool,
    allowed: Vec<String>,
}

thread_local! {
    /// Whether the user caused each window.open that wry has yet to report, oldest first.
    static POPUPS: RefCell<VecDeque<bool>> = const { RefCell::new(VecDeque::new()) };
    static MEDIA: Cell<bool> = const { Cell::new(false) };
    /// Whether the next view is for a tab that a page opened.
    static OPENED: Cell<bool> = const { Cell::new(false) };
    static BLOCKING: RefCell<Blocking> = const { RefCell::new(Blocking { enabled: false, allowed: Vec::new() }) };
}

fn string(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut text = PWSTR::null();
    if read(&mut text).is_ok() { take_pwstr(text) } else { String::new() }
}

pub fn configure<'a>(builder: WebViewBuilder<'a>, host: &Host, ui: bool) -> WebViewBuilder<'a> {
    builder
        .with_additional_browser_args(arguments())
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(!ui)
        .with_theme(theme(host.dark.get()))
}

fn theme(dark: bool) -> Theme {
    if dark { Theme::Dark } else { Theme::Light }
}

pub fn configure_popup<'a>(builder: WebViewBuilder<'a>, opener: &NewWindowOpener) -> WebViewBuilder<'a> {
    OPENED.set(true);
    builder.with_environment(opener.environment.clone())
}

pub fn popup_response(view: &WebView) -> NewWindowResponse {
    NewWindowResponse::Create { webview: view.webview() }
}

/// The engine's own identity is a full browser's.
pub fn user_agent() -> Option<String> {
    None
}

pub fn popup_allowed() -> bool {
    POPUPS.with_borrow_mut(VecDeque::pop_front).unwrap_or(true)
}

pub fn hook(view: &WebView, source: Source, proxy: &Proxy) {
    if let Err(e) = hook_keys(view, source, proxy.clone()) {
        eprintln!("keyboard shortcuts unavailable: {e}");
    }
    if let Source::Tab(id) = source
        && let Err(e) = hook_tab(view, id, proxy)
    {
        eprintln!("some tab events are unavailable: {e}");
    }
}

fn hook_keys(view: &WebView, source: Source, proxy: Proxy) -> Result<()> {
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
        let mut code = 0;
        unsafe {
            args.KeyEventKind(&mut kind)?;
            args.VirtualKey(&mut code)?;
        }
        if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN {
            return Ok(());
        }
        let held = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
        let mods = keys::Mods { ctrl: held(VK_CONTROL.0), shift: held(VK_SHIFT.0), alt: held(VK_MENU.0) };
        // Virtual key codes follow the key's position on Thai layouts, so shortcuts work in both languages.
        if let Some((key, command)) = key_name(code).and_then(|k| keys::lookup(mods, &k).map(|c| (k, c))) {
            if matches!(source, Source::Tab(_)) && keys::page_first(&command, &key) {
                let _ = proxy.send_event(Msg::SoftKey(source, command, 0));
            } else {
                unsafe { args.SetHandled(true)? };
                let _ = proxy.send_event(Msg::Key(source, command));
            }
        }
        Ok(())
    }));
    unsafe { view.controller().add_AcceleratorKeyPressed(&handler, &mut 0) }
}

fn key_name(code: u32) -> Option<String> {
    let name = match code {
        0x30..=0x39 | 0x41..=0x5a => return char::from_u32(code).map(|c| c.to_ascii_lowercase().to_string()),
        0x60..=0x69 => return Some((code - 0x60).to_string()),
        0x70..=0x7b => return Some(format!("f{}", code - 0x6f)),
        0x09 => "tab",
        0x21 => "pageup",
        0x22 => "pagedown",
        0x24 => "home",
        0x25 => "left",
        0x27 => "right",
        0x2e => "delete",
        0xbb | 0x6b => "plus",
        0xbd | 0x6d => "minus",
        _ => return None,
    };
    Some(name.into())
}

fn hook_tab(view: &WebView, id: u32, proxy: &Proxy) -> Result<()> {
    let webview = view.webview();
    let send = |msg: fn(u32) -> Msg| {
        let proxy = proxy.clone();
        move || {
            let _ = proxy.send_event(msg(id));
        }
    };
    unsafe {
        webview.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                let mut by_user = BOOL::default();
                if let Some(args) = args {
                    args.IsUserInitiated(&mut by_user)?;
                }
                POPUPS.with_borrow_mut(|p| p.push_back(by_user.as_bool()));
                Ok(())
            })),
            &mut 0,
        )?;
        let urls = proxy.clone();
        webview.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |webview, _| {
                if let Some(webview) = webview {
                    let _ = urls.send_event(Msg::Url(id, string(|p| webview.Source(p))));
                }
                Ok(())
            })),
            &mut 0,
        )?;
        let screens = proxy.clone();
        webview.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |webview, _| {
                if let Some(webview) = webview {
                    let mut on = BOOL::default();
                    webview.ContainsFullScreenElement(&mut on)?;
                    let _ = screens.send_event(Msg::Fullscreen(id, on.as_bool()));
                }
                Ok(())
            })),
            &mut 0,
        )?;
        let close = send(Msg::CloseTab);
        webview.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                close();
                Ok(())
            })),
            &mut 0,
        )?;
        hook_pdf(&webview)?;
        catch_pdf(&webview, OPENED.take())?;
        if let Err(e) = hook_viewer(&webview, id, proxy).and_then(|()| hook_frames(&webview, id, proxy)) {
            eprintln!("PDF files in pages print with the system's dialog: {e}");
        }
        if let Err(e) = hook_media(&webview, id, proxy) {
            eprintln!("videos in frames are not found: {e}");
        }
        let crashed = send(Msg::Crashed);
        webview.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                if let Some(args) = args {
                    args.ProcessFailedKind(&mut kind)?;
                }
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                {
                    crashed();
                }
                Ok(())
            })),
            &mut 0,
        )?;
        let audio = send(Msg::Audio);
        webview.cast::<ICoreWebView2_8>()?.add_IsDocumentPlayingAudioChanged(
            &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                audio();
                Ok(())
            })),
            &mut 0,
        )?;
        let environment = view.environment();
        webview.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |webview, args| {
                let (Some(webview), Some(args)) = (webview, args) else { return Ok(()) };
                let host = |url: String| url::Url::parse(&url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_default();
                let request = args.Request()?;
                let target = host(string(|p| request.Uri(p)));
                let page = host(string(|p| webview.Source(p)));
                if BLOCKING.with_borrow(|b| b.enabled && block::should_block(&target, &page, &b.allowed)) {
                    args.SetResponse(&environment.CreateWebResourceResponse(None, 403, h!("Blocked"), h!(""))?)?;
                }
                Ok(())
            })),
            &mut 0,
        )?;
        // Only requests that match the list reach the handler, so other traffic is not slowed down.
        for domain in block::domains() {
            let mut patterns = vec![format!("*://{domain}/*"), format!("*://*.{domain}/*")];
            if cfg!(feature = "testing") {
                // The test server is on its own port, which the patterns above do not match.
                patterns.push(format!("*://{domain}:*/*"));
            }
            for pattern in patterns {
                #[allow(deprecated)]
                webview.AddWebResourceRequestedFilter(&HSTRING::from(pattern), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            }
        }
    }
    Ok(())
}

pub fn tune_tab(view: &WebView, host: &Host) {
    unsafe {
        if let Ok(settings) = view.webview().Settings().and_then(|s| s.cast::<ICoreWebView2Settings4>()) {
            let _ = settings.SetIsPasswordAutosaveEnabled(host.save_passwords.get() && !host.private);
            let _ = settings.SetIsGeneralAutofillEnabled(host.keep_forms.get() && !host.private);
            let _ = settings.SetIsStatusBarEnabled(true);
        }
    }
}

pub fn prepare_filter(settings: &Settings, proxy: &Proxy) {
    BLOCKING.set(Blocking { enabled: settings.block, allowed: settings.block_off.clone() });
    let _ = proxy.send_event(Msg::FilterReady);
}

pub fn apply_filter(_view: &WebView) {}

/// Loads a page again with everything in it, past what the engine kept.
pub fn reload_all(view: &WebView) {
    devtools(&view.webview(), w!("Page.reload"), &json!({"ignoreCache": true}), |_| {});
}

/// Hidden tabs hand memory back to the system but keep running.
pub fn set_background(view: &WebView, background: bool) {
    let _ = view.set_memory_usage_level(if background { MemoryUsageLevel::Low } else { MemoryUsageLevel::Normal });
}

/// Stops a hidden page. Showing it again starts it again.
pub fn freeze(view: &WebView) {
    if let Ok(v) = view.webview().cast::<ICoreWebView2_3>() {
        let _ = unsafe { v.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))) };
    }
}

pub type Operation = ICoreWebView2DownloadOperation;

impl Transfer for Operation {
    fn url(&self) -> String {
        string(|p| unsafe { self.Uri(p) })
    }

    fn bytes(&self) -> (u64, u64) {
        let (mut got, mut all) = (0, 0);
        let _ = unsafe { self.BytesReceived(&mut got).and_then(|()| self.TotalBytesToReceive(&mut all)) };
        (got.max(0) as u64, all.max(0) as u64)
    }

    fn stop(&self) {
        let _ = unsafe { self.Cancel() };
    }

    fn kind(&self) -> String {
        string(|p| unsafe { self.MimeType(p) })
    }

    fn file(&self, alone: bool) -> Look {
        let path = string(|p| unsafe { self.ResultFilePath(p) });
        let (got, all) = self.bytes();
        if alone {
            // The engine keeps the file open while it writes, so nobody else gets it for themselves.
            let opened = std::fs::OpenOptions::new().write(true).share_mode(0).open(&path);
            if opened.is_err_and(|e| e.raw_os_error() == Some(ERROR_SHARING_VIOLATION.0 as i32)) {
                return Look::Busy;
            }
        } else if all == 0 || got != all {
            return Look::Busy;
        }
        let length = std::fs::metadata(&path).map_or(0, |m| m.len());
        if length > 0 && (all == 0 || length == all) { Look::Whole } else { Look::Broken }
    }
}

/// The interface lies under the page, and a hole in the page shows a menu of the interface.
pub const OVERLAY: bool = true;

/// `hole` is the left, top, width and height in the page, before scaling.
pub fn uncover(_ui: &WebView, tab: Option<&WebView>, hole: Option<[f64; 4]>, scale: f64, _focus: bool) {
    let Some(tab) = tab else { return };
    unsafe {
        let region = hole.map(|hole| {
            let [x, y, w, h] = hole.map(|v| (v * scale).round() as i32);
            let round = (24.0 * scale) as i32;
            // Larger than any window, so that it still fits after a change of size.
            let page = CreateRectRgn(0, 0, 32_000, 32_000);
            let menu = CreateRoundRectRgn(x, y, x + w + 1, y + h + 1, round, round);
            CombineRgn(Some(page), Some(page), Some(menu), RGN_DIFF);
            let _ = DeleteObject(menu.into());
            page
        });
        // The window owns the region from here on.
        SetWindowRgn(tab.hwnd(), region, true);
    }
}

pub fn set_theme(view: &WebView, dark: bool) {
    let _ = view.set_theme(theme(dark));
}

/// The identity of the engine and its cookies for an address, ready for a request.
pub fn identity(view: &WebView, url: &str, done: impl FnOnce(String) + 'static) -> String {
    let webview = view.webview();
    let handler = GetCookiesCompletedHandler::create(Box::new(move |_, list| {
        let mut count = 0;
        let mut pairs = Vec::new();
        if let Some(list) = list {
            unsafe { list.Count(&mut count)? };
            for n in 0..count {
                let cookie = unsafe { list.GetValueAtIndex(n)? };
                pairs.push((string(|p| unsafe { cookie.Name(p) }), string(|p| unsafe { cookie.Value(p) })));
            }
        }
        done(crate::view::cookie_line(pairs.into_iter()));
        Ok(())
    }));
    // Without an answer the job goes on after a moment, without cookies.
    if let Err(e) = webview.cast::<ICoreWebView2_2>().and_then(|v| unsafe { v.CookieManager()?.GetCookies(&HSTRING::from(url), &handler) }) {
        eprintln!("the cookies are unavailable: {e}");
    }
    unsafe { webview.Settings() }.and_then(|s| s.cast::<ICoreWebView2Settings2>()).map(|s| string(|p| unsafe { s.UserAgent(p) })).unwrap_or_default()
}

/// Turns the search for videos in the answers that pages get on or off.
pub fn watch_media(on: bool) {
    MEDIA.set(on);
}

/// The scripts in a page do not reach what frames inside frames play, but the engine tells about every answer.
fn hook_media(webview: &ICoreWebView2, id: u32, proxy: &Proxy) -> Result<()> {
    let proxy = proxy.clone();
    let answered = WebResourceResponseReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args.filter(|_| MEDIA.get()) else { return Ok(()) };
        unsafe {
            let request = args.Request()?;
            let (url, sent) = (string(|p| request.Uri(p)), request.Headers()?);
            // The parts of a stream are videos too. Only what a player element asks for itself is a whole one.
            let whole = || matches!(string(|p| sent.GetHeader(w!("Sec-Fetch-Dest"), p)).as_str(), "video" | "audio");
            let answer = args.Response()?;
            let mut status = 0;
            answer.StatusCode(&mut status)?;
            let kind = answer.Headers().map(|h| string(|p| h.GetHeader(w!("Content-Type"), p))).unwrap_or_default();
            if (200..300).contains(&status) && (crate::view::is_playlist(&url, &kind) || whole()) {
                let _ = proxy.send_event(Msg::Media(id, url, string(|p| sent.GetHeader(w!("Referer"), p))));
            }
        }
        Ok(())
    }));
    unsafe { webview.cast::<ICoreWebView2_2>()?.add_WebResourceResponseReceived(&answered, &mut 0) }
}

pub fn is_playing(view: &WebView) -> bool {
    let mut playing = BOOL::default();
    let read = view.webview().cast::<ICoreWebView2_8>().and_then(|v| unsafe { v.IsDocumentPlayingAudio(&mut playing) });
    read.is_ok() && playing.as_bool()
}

pub fn set_muted(view: &WebView, muted: bool) {
    if let Ok(v) = view.webview().cast::<ICoreWebView2_8>() {
        let _ = unsafe { v.SetIsMuted(muted) };
    }
}

pub fn prepare_window(_host: &Rc<Host>) {}

pub fn show_menu(window: &Window, menu: &muda::Menu) {
    unsafe { menu.show_context_menu_for_hwnd(window.hwnd(), None) };
}

fn shell(verb: PCWSTR, target: &HSTRING, arguments: PCWSTR) {
    unsafe { ShellExecuteW(None, verb, target, arguments, None, SW_SHOWNORMAL) };
}

pub fn open_external(target: &str) {
    shell(w!("open"), &HSTRING::from(target), PCWSTR::null());
}

pub fn reveal(path: &Path) {
    let argument = HSTRING::from(format!("/select,\"{}\"", path.display()));
    shell(w!("open"), h!("explorer.exe"), PCWSTR(argument.as_ptr()));
}

/// Where an app's installer put it, for this user or for everyone.
pub fn addon(addon: &crate::addons::Addon) -> Option<PathBuf> {
    let key = HSTRING::from(format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", addon.key));
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|root| {
        let mut text = [0u16; 1024];
        let mut size = size_of_val(&text) as u32;
        // SAFETY: size is the length of the buffer in bytes. The text always comes with a zero at the end.
        let read = unsafe { RegGetValueW(root, &key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
        read.ok().ok()?;
        let length = text.iter().position(|c| *c == 0)?;
        let exe = PathBuf::from(String::from_utf16(&text[..length]).ok()?).join(addon.exe);
        exe.is_file().then_some(exe)
    })
}

pub fn open_with(app: &Path, option: Option<&str>, target: &str) -> std::io::Result<()> {
    let mut command = std::process::Command::new(app);
    if let Some(folder) = app.parent() {
        command.current_dir(folder);
    }
    command.args(option).arg(target).spawn().map(drop)
}

struct Clipboard;

impl Clipboard {
    /// Another program may hold the clipboard for a moment.
    fn open() -> Option<Self> {
        (0..10).find_map(|_| {
            let opened = unsafe { OpenClipboard(None) }.is_ok();
            if !opened {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            opened.then_some(Self)
        })
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

pub fn read_clipboard() -> Option<String> {
    let _open = Clipboard::open()?;
    // SAFETY: the clipboard stays open, so the block stays valid. Its length is checked as well as its end mark.
    unsafe {
        let block = HGLOBAL(GetClipboardData(u32::from(CF_UNICODETEXT.0)).ok()?.0);
        let start = GlobalLock(block).cast::<u16>();
        if start.is_null() {
            return None;
        }
        let units = std::slice::from_raw_parts(start, GlobalSize(block) / 2);
        let text = String::from_utf16_lossy(&units[..units.iter().position(|u| *u == 0).unwrap_or(units.len())]);
        let _ = GlobalUnlock(block);
        (!text.is_empty()).then_some(text)
    }
}

pub fn write_clipboard(text: &str) {
    put_on_clipboard(text, false);
}

/// Calls a method of the browser's debugging interface, which stays inside this process.
pub fn devtools(webview: &ICoreWebView2, method: PCWSTR, parameters: &serde_json::Value, done: impl FnOnce(std::result::Result<serde_json::Value, String>) + 'static) {
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, text| {
        done(result.map_err(|e| e.to_string()).and_then(|()| serde_json::from_str(&text).map_err(|e| e.to_string())));
        Ok(())
    }));
    if let Err(e) = unsafe { webview.CallDevToolsProtocolMethod(method, &HSTRING::from(parameters.to_string()), &handler) } {
        eprintln!("the engine refused a request: {e}");
    }
}

pub fn capture(view: &WebView, full: bool, sink: Sink) {
    let webview = view.webview();
    let next = webview.clone();
    devtools(&webview, w!("Page.getLayoutMetrics"), &json!({}), move |metrics| {
        let area = metrics.map(|m| {
            let get = |part: &str, name: &str| m[part][name].as_f64().unwrap_or(0.0);
            if full {
                (0.0, 0.0, get("cssContentSize", "width"), get("cssContentSize", "height").min(capture::TALLEST))
            } else {
                let port = "cssVisualViewport";
                (get(port, "pageX"), get(port, "pageY"), get(port, "clientWidth"), get(port, "clientHeight"))
            }
        });
        match area {
            Ok((x, y, width, height)) if width >= 1.0 && height >= 1.0 => {
                sink.size(width, height);
                capture_slice(next, sink, (x, y, width, y + height), full);
            }
            Ok(_) => sink.fail("the page is empty".into()),
            Err(e) => sink.fail(e),
        }
    });
}

/// Takes one part and then the ones below it.
fn capture_slice(webview: ICoreWebView2, sink: Sink, (x, y, width, bottom): (f64, f64, f64, f64), full: bool) {
    let height = (bottom - y).min(capture::SLICE);
    if height < 0.5 {
        return sink.end();
    }
    let request = json!({
        "format": "png", "optimizeForSpeed": true, "captureBeyondViewport": full,
        "clip": {"x": x, "y": y, "width": width, "height": height, "scale": 1},
    });
    let next = webview.clone();
    devtools(&webview, w!("Page.captureScreenshot"), &request, move |answer| match answer {
        Ok(mut answer) => match answer["data"].take() {
            serde_json::Value::String(data) => {
                sink.piece(Piece::PngBase64(data));
                capture_slice(next, sink, (x, y + height, width, bottom), full);
            }
            _ => sink.fail("no picture".into()),
        },
        Err(e) => sink.fail(e),
    });
}

/// Keeps the text out of the clipboard history and the cloud clipboard.
pub fn write_secret(text: &str) {
    put_on_clipboard(text, true);
}

fn put_on_clipboard(text: &str, secret: bool) {
    let Some(_open) = Clipboard::open() else { return };
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the block is large enough for the text, and Windows owns it once it is on the clipboard.
    unsafe {
        let _ = EmptyClipboard();
        let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2) else { return };
        let start = GlobalLock(block).cast::<u16>();
        if start.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(units.as_ptr(), start, units.len());
        let _ = GlobalUnlock(block);
        let _ = SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(HANDLE(block.0)));
        if secret && let Ok(mark) = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, 4) {
            let format = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
            let _ = SetClipboardData(format, Some(HANDLE(mark.0)));
        }
    }
}

const DEVICE_KEY: &HSTRING = h!("IngUn Browser");

/// Windows Hello: face, fingerprint or PIN.
/// Deletes the logins and form entries that the engine saved for the whole profile.
pub fn forget_passwords(view: &WebView) {
    let kinds = COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE | COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL;
    let done = ClearBrowsingDataCompletedHandler::create(Box::new(|result| result));
    let clear = || unsafe { view.webview().cast::<ICoreWebView2_13>()?.Profile()?.cast::<ICoreWebView2Profile2>()?.ClearBrowsingData(kinds, &done) };
    if let Err(e) = clear() {
        eprintln!("could not delete the engine's passwords: {e}");
    }
}

pub fn forget_device_key() {
    if let Err(e) = KeyCredentialManager::DeleteAsync(DEVICE_KEY).and_then(|a| a.join()) {
        eprintln!("could not delete the Windows Hello key: {e}");
    }
}

pub fn has_device_key() -> bool {
    thread_local!(static FOUND: bool = KeyCredentialManager::IsSupportedAsync().and_then(|a| a.join()).unwrap_or(false));
    FOUND.with(|f| *f)
}

/// Windows Hello keeps a private key in the security chip and signs a fixed text after the user
/// proved who they are. The same text always gives the same signature, and only this computer can
/// make it, so the signature serves as a secret. Shows a system dialog; call it on its own thread.
pub fn device_key(create: bool) -> std::result::Result<Zeroizing<String>, String> {
    let sign = || -> Result<Zeroizing<String>> {
        let found = if create {
            KeyCredentialManager::RequestCreateAsync(DEVICE_KEY, KeyCredentialCreationOption::ReplaceExisting)?.join()?
        } else {
            KeyCredentialManager::OpenAsync(DEVICE_KEY)?.join()?
        };
        if found.Status()? != KeyCredentialStatus::Success {
            return Err(E_ACCESSDENIED.into());
        }
        let text = CryptographicBuffer::CreateFromByteArray(b"IngUn Browser account key 1")?;
        let signed = found.Credential()?.RequestSignAsync(&text)?.join()?;
        if signed.Status()? != KeyCredentialStatus::Success {
            return Err(E_ACCESSDENIED.into());
        }
        Ok(Zeroizing::new(CryptographicBuffer::EncodeToBase64String(&signed.Result()?)?.to_string()))
    };
    sign().map_err(|e| e.to_string())
}

pub fn pick_folder(window: &Window, start: &Path) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(start).pick_folder()
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_place(window: &Window, folder: &Path, name: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(folder).set_file_name(name).save_file()
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_target(window: &Window, folder: &Path, name: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(folder).set_file_name(name).add_filter("PDF", &["pdf"]).save_file()
}

pub fn default_browser_settings() {
    open_external("ms-settings:defaultapps?registeredAppUser=IngUn%20Browser");
}

pub fn missing_engine(_error: &str) {
    let answer = unsafe {
        MessageBoxW(
            None::<HWND>,
            w!(
                "IngUn Browser ต้องใช้ Microsoft Edge WebView2 Runtime ซึ่งยังไม่มีในเครื่องนี้\nต้องการเปิดหน้าดาวน์โหลดหรือไม่\n\nIngUn Browser needs the Microsoft Edge WebView2 Runtime, which is not installed.\nOpen the download page?"
            ),
            w!("IngUn Browser"),
            MB_YESNO | MB_ICONERROR,
        )
    };
    if answer == IDYES {
        open_external("https://developer.microsoft.com/microsoft-edge/webview2/");
    }
}

