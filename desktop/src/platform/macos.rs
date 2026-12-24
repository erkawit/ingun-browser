use crate::{Msg, Proxy, Source, block, store::Settings, view::Host};
use block2::{Block, RcBlock};
use muda::ContextMenu;
use objc2::{
    MainThreadMarker, MainThreadOnly,
    ffi::class_addMethod,
    rc::Retained,
    runtime::{AnyObject, Bool, Imp, Sel},
    sel,
};
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSPasteboard, NSPasteboardTypeString, NSTextField};
use objc2_foundation::{NSBundle, NSError, NSPoint, NSRect, NSSize, NSString};
use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKWebView};
use std::{
    cell::{Cell, RefCell},
    ffi::c_char,
    path::Path,
    process::Command,
    rc::Rc,
};
use tao::{platform::macos::WindowExtMacOS, window::Window};
use wry::{NewWindowOpener, NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtMacos, WebViewExtMacOS};

thread_local! {
    static RULES: RefCell<Option<Retained<WKContentRuleList>>> = const { RefCell::new(None) };
    static DIALOGS_ADDED: Cell<bool> = const { Cell::new(false) };
    /// Lets the delegate methods below report which web view asked to close.
    static CLOSING: RefCell<Vec<(usize, u32, Proxy)>> = const { RefCell::new(Vec::new()) };
}

pub fn configure<'a>(builder: WebViewBuilder<'a>, _host: &Host, _ui: bool) -> WebViewBuilder<'a> {
    builder.with_accept_first_mouse(true)
}

pub fn configure_popup<'a>(builder: WebViewBuilder<'a>, opener: &NewWindowOpener) -> WebViewBuilder<'a> {
    builder.with_webview_configuration(opener.target_configuration.clone())
}

pub fn popup_response(view: &WebView) -> NewWindowResponse {
    NewWindowResponse::Create { webview: Retained::into_super(view.webview()) }
}

/// Embedded WebKit leaves out Safari's name, so GitHub and Google call it an unsupported browser.
/// The version is that of the installed Safari, which uses the same engine.
pub fn user_agent() -> Option<String> {
    let version = NSBundle::bundleWithPath(&NSString::from_str("/Applications/Safari.app"))?
        .objectForInfoDictionaryKey(&NSString::from_str("CFBundleShortVersionString"))?
        .downcast::<NSString>()
        .ok()?;
    Some(format!(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/{version} Safari/605.1.15"
    ))
}

/// WebKit itself refuses windows the user did not ask for; see `tune_tab`.
pub fn popup_allowed() -> bool {
    true
}

pub fn hook(view: &WebView, source: Source, proxy: &Proxy) {
    let webview = view.webview();
    if !DIALOGS_ADDED.replace(true)
        && let Some(delegate) = unsafe { webview.UIDelegate() }
    {
        let object: &AnyObject = (*delegate).as_ref();
        add_dialogs(object);
        // WebKit remembers which methods the delegate has, so set it again.
        unsafe {
            webview.setUIDelegate(None);
            webview.setUIDelegate(Some(&delegate));
        }
    }
    if let Source::Tab(id) = source {
        CLOSING.with_borrow_mut(|c| c.push((Retained::as_ptr(&webview) as usize, id, proxy.clone())));
    }
}

/// wry's delegate has no alert, confirm, prompt or window.close, so pages could not use them.
fn add_dialogs(delegate: &AnyObject) {
    type Class = objc2::runtime::AnyClass;
    let class = delegate.class() as *const Class as *mut Class;
    let add = |name: Sel, imp: Imp, types: &'static [u8]| unsafe {
        class_addMethod(class, name, imp, types.as_ptr().cast::<c_char>());
    };
    unsafe {
        add(
            sel!(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:),
            std::mem::transmute::<*const (), Imp>(alert as *const ()),
            b"v@:@@@@?\0",
        );
        add(
            sel!(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:),
            std::mem::transmute::<*const (), Imp>(confirm as *const ()),
            b"v@:@@@@?\0",
        );
        add(
            sel!(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:),
            std::mem::transmute::<*const (), Imp>(prompt as *const ()),
            b"v@:@@@@@?\0",
        );
        add(sel!(webViewDidClose:), std::mem::transmute::<*const (), Imp>(did_close as *const ()), b"v@:@\0");
    }
}

fn dialog(view: &WKWebView, message: &NSString, cancel: bool) -> Option<Retained<NSAlert>> {
    let alert = NSAlert::new(MainThreadMarker::new()?);
    let site = unsafe { view.URL() }.and_then(|u| u.host()).map(|h| h.to_string()).unwrap_or_default();
    alert.setMessageText(&NSString::from_str(&site));
    alert.setInformativeText(message);
    alert.addButtonWithTitle(&NSString::from_str("OK"));
    if cancel {
        alert.addButtonWithTitle(&NSString::from_str("Cancel"));
    }
    Some(alert)
}

unsafe extern "C-unwind" fn alert(_: &AnyObject, _: Sel, view: &WKWebView, message: &NSString, _: &AnyObject, done: &Block<dyn Fn()>) {
    if let Some(alert) = dialog(view, message, false) {
        alert.runModal();
    }
    done.call(());
}

unsafe extern "C-unwind" fn confirm(_: &AnyObject, _: Sel, view: &WKWebView, message: &NSString, _: &AnyObject, done: &Block<dyn Fn(Bool)>) {
    let yes = dialog(view, message, true).is_some_and(|a| a.runModal() == NSAlertFirstButtonReturn);
    done.call((Bool::new(yes),));
}

unsafe extern "C-unwind" fn prompt(
    _: &AnyObject,
    _: Sel,
    view: &WKWebView,
    message: &NSString,
    default: Option<&NSString>,
    _: &AnyObject,
    done: &Block<dyn Fn(*mut NSString)>,
) {
    let mut answer = None;
    if let (Some(alert), Some(mtm)) = (dialog(view, message, true), MainThreadMarker::new()) {
        let field = NSTextField::initWithFrame(NSTextField::alloc(mtm), NSRect::new(NSPoint::ZERO, NSSize::new(280.0, 24.0)));
        if let Some(text) = default {
            field.setStringValue(text);
        }
        alert.setAccessoryView(Some(&field));
        if alert.runModal() == NSAlertFirstButtonReturn {
            answer = Some(field.stringValue());
        }
    }
    let text = answer.as_ref().map_or(std::ptr::null_mut(), |a| Retained::as_ptr(a).cast_mut());
    done.call((text,));
}

unsafe extern "C-unwind" fn did_close(_: &AnyObject, _: Sel, view: &WKWebView) {
    let address = view as *const WKWebView as usize;
    CLOSING.with_borrow(|c| {
        if let Some((_, id, proxy)) = c.iter().rev().find(|(a, _, _)| *a == address) {
            let _ = proxy.send_event(Msg::CloseTab(*id));
        }
    });
}

pub fn forget(id: u32) {
    CLOSING.with_borrow_mut(|c| c.retain(|(_, i, _)| *i != id));
}

pub fn tune_tab(view: &WebView, _host: &Host) {
    unsafe {
        let webview = view.webview();
        webview.configuration().preferences().setJavaScriptCanOpenWindowsAutomatically(false);
        webview.setAllowsMagnification(true);
    }
}

pub fn prepare_filter(settings: &Settings, proxy: &Proxy) {
    let proxy = proxy.clone();
    if !settings.block {
        RULES.set(None);
        let _ = proxy.send_event(Msg::FilterReady);
        return;
    }
    let Some(store) = MainThreadMarker::new().and_then(|mtm| unsafe { WKContentRuleListStore::defaultStore(mtm) }) else { return };
    let done = RcBlock::new(move |list: *mut WKContentRuleList, error: *mut NSError| {
        // SAFETY: WebKit passes valid objects or null, on the main thread.
        unsafe {
            if let Some(error) = error.as_ref() {
                eprintln!("ad blocking unavailable: {error}");
            }
            RULES.set(Retained::retain(list));
        }
        let _ = proxy.send_event(Msg::FilterReady);
    });
    unsafe {
        store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
            Some(&NSString::from_str("ingun")),
            Some(&NSString::from_str(&block::webkit_rules(&settings.block_off))),
            Some(&done),
        );
    }
}

pub fn apply_filter(view: &WebView) {
    let manager = view.manager();
    unsafe {
        manager.removeAllContentRuleLists();
        RULES.with_borrow(|rules| {
            if let Some(rules) = rules {
                manager.addContentRuleList(rules);
            }
        });
    }
}

/// WebKit lowers the priority of hidden views by itself.
pub fn set_background(_view: &WebView, _background: bool) {}

/// Pages follow the window's appearance.
pub fn set_theme(_view: &WebView, _dark: bool) {}

/// There is no public way to ask; the page is asked instead before a tab sleeps.
pub fn is_playing(_view: &WebView) -> bool {
    false
}

pub fn set_muted(_view: &WebView, _muted: bool) {}

/// WebKit reports neither in-page address changes nor failed loads through wry.
pub fn is_loading(view: &WebView) -> bool {
    unsafe { view.webview().isLoading() }
}

pub fn prepare_window(_host: &Rc<Host>) {}

pub fn show_menu(window: &Window, menu: &muda::Menu) {
    unsafe { menu.show_context_menu_for_nsview(window.ns_view(), None) };
}

pub fn open_external(target: &str) {
    let _ = Command::new("/usr/bin/open").arg(target).spawn();
}

pub fn reveal(path: &Path) {
    let _ = Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
}

pub fn read_clipboard() -> Option<String> {
    let text = NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString })?.to_string();
    (!text.is_empty()).then_some(text)
}

pub fn write_clipboard(text: &str) {
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    board.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
}

/// Clipboard managers skip what is marked as concealed.
pub fn write_secret(text: &str) {
    write_clipboard(text);
    NSPasteboard::generalPasteboard().setString_forType(&NSString::new(), &NSString::from_str("org.nspasteboard.ConcealedType"));
}

/// The keychain keeps items behind Touch ID only for signed apps.
pub fn has_device_key() -> bool {
    false
}

pub fn device_key(_create: bool) -> Result<zeroize::Zeroizing<String>, String> {
    Err("not available".into())
}

pub fn pick_folder(window: &Window, start: &Path) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(start).pick_folder()
}

pub fn default_browser_settings() {
    open_external("x-apple.systempreferences:com.apple.Desktop-Settings.extension");
}

pub fn missing_engine(error: &str) {
    eprintln!("WebKit is unavailable: {error}");
}
