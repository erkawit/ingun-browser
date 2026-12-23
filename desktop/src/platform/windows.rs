use crate::{Msg, Proxy, Source, block, keys, store::Settings, view::Host};
use muda::ContextMenu;
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::Path,
    rc::Rc,
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::HWND,
        UI::{
            Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT},
            Shell::ShellExecuteW,
            WindowsAndMessaging::{IDYES, MB_ICONERROR, MB_YESNO, MessageBoxW, SW_SHOWNORMAL},
        },
    },
    core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result, h, w},
};
use wry::{
    MemoryUsageLevel, NewWindowOpener, NewWindowResponse, Theme, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows,
};

/// The process model flag lets tabs of the same site share a process. SmartScreen stays on,
/// unlike in wry's defaults. Every view must use the same arguments to share one browser process.
const ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI --process-per-site";

struct Blocking {
    enabled: bool,
    allowed: Vec<String>,
}

thread_local! {
    /// Whether the user caused each window.open that wry has yet to report, oldest first.
    static POPUPS: RefCell<VecDeque<bool>> = const { RefCell::new(VecDeque::new()) };
    static BLOCKING: RefCell<Blocking> = const { RefCell::new(Blocking { enabled: false, allowed: Vec::new() }) };
}

fn string(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut text = PWSTR::null();
    if read(&mut text).is_ok() { take_pwstr(text) } else { String::new() }
}

pub fn configure<'a>(builder: WebViewBuilder<'a>, host: &Host, ui: bool) -> WebViewBuilder<'a> {
    builder
        .with_additional_browser_args(ARGUMENTS)
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(!ui)
        .with_theme(theme(host.dark.get()))
}

fn theme(dark: bool) -> Theme {
    if dark { Theme::Dark } else { Theme::Light }
}

pub fn configure_popup<'a>(builder: WebViewBuilder<'a>, opener: &NewWindowOpener) -> WebViewBuilder<'a> {
    builder.with_environment(opener.environment.clone())
}

pub fn popup_response(view: &WebView) -> NewWindowResponse {
    NewWindowResponse::Create { webview: view.webview() }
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
        if let Some(command) = key_name(code).and_then(|k| keys::lookup(mods, &k)) {
            unsafe { args.SetHandled(true)? };
            let _ = proxy.send_event(Msg::Key(source, command));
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
            let _ = settings.SetIsStatusBarEnabled(true);
        }
    }
}

pub fn prepare_filter(settings: &Settings, proxy: &Proxy) {
    BLOCKING.set(Blocking { enabled: settings.block, allowed: settings.block_off.clone() });
    let _ = proxy.send_event(Msg::FilterReady);
}

pub fn apply_filter(_view: &WebView) {}

/// Hidden tabs hand memory back to the system but keep running.
pub fn set_background(view: &WebView, background: bool) {
    let _ = view.set_memory_usage_level(if background { MemoryUsageLevel::Low } else { MemoryUsageLevel::Normal });
}

pub fn set_theme(view: &WebView, dark: bool) {
    let _ = view.set_theme(theme(dark));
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

