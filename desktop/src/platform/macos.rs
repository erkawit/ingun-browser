use crate::{Msg, Proxy, Source, block, capture::{self, Piece, Sink, Slice}, running::{self, Asked, Transfer}, store::Settings, view::Host};
use block2::{Block, RcBlock};
use muda::ContextMenu;
use objc2::{
    MainThreadMarker, MainThreadOnly, Message,
    ffi::{class_addMethod, class_replaceMethod},
    rc::Retained,
    runtime::{AnyClass, AnyObject, Bool, Imp, Sel},
    sel,
};
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSPasteboard, NSPasteboardTypeString, NSTextField, NSWindowOrderingMode, NSWorkspace};
use objc2_core_foundation::CFData;
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGDataProvider, CGImageAlphaInfo, CGPDFBox, CGPDFDocument, CGPDFPage,
};
use objc2_foundation::{NSArray, NSBundle, NSData, NSDictionary, NSError, NSHTTPCookie, NSObjectNSKeyValueCoding, NSNumber, NSPoint, NSProgressReporting, NSRect, NSSize, NSString, NSURL, NSURLResponse};
use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKDownload, WKPDFConfiguration, WKWebView};
use std::{
    cell::{Cell, RefCell},
    ffi::c_char,
    io,
    path::{Path, PathBuf},
    process::Command,
    ptr::NonNull,
    rc::Rc,
};
use tao::{platform::macos::WindowExtMacOS, window::Window};
use wry::{NewWindowOpener, NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtMacos, WebViewExtMacOS};

thread_local! {
    static RULES: RefCell<Option<Retained<WKContentRuleList>>> = const { RefCell::new(None) };
    static CHOOSE: Cell<Option<Choose>> = const { Cell::new(None) };
    static DIALOGS_ADDED: Cell<bool> = const { Cell::new(false) };
    /// Lets the delegate methods below report which web view asked to close.
    static CLOSING: RefCell<Vec<(usize, u32, Proxy)>> = const { RefCell::new(Vec::new()) };
}

/// The delegate method that picks the file for a download.
type Choose = unsafe extern "C-unwind" fn(&AnyObject, Sel, &WKDownload, &NSURLResponse, &NSString, &Block<dyn Fn(*const NSURL)>);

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

/// wry keeps running downloads to itself, so its delegate also reports them here.
fn watch_downloads() {
    if CHOOSE.get().is_some() {
        return;
    }
    let name = sel!(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:);
    // The full name also has the module and the version of wry in it.
    let Some(class) = AnyClass::classes().iter().copied().find(|c| c.name().to_string_lossy().contains("WryDownloadDelegate")) else {
        return eprintln!("the progress of downloads is unavailable");
    };
    unsafe {
        let new = std::mem::transmute::<*const (), Imp>(choose as *const ());
        if let Some(old) = class_replaceMethod(class as *const AnyClass as *mut AnyClass, name, new, c"v@:@@@@?".as_ptr()) {
            CHOOSE.set(Some(std::mem::transmute::<Imp, Choose>(old)));
        }
    }
}

unsafe extern "C-unwind" fn choose(this: &AnyObject, name: Sel, download: &WKDownload, answer: &NSURLResponse, file: &NSString, done: &Block<dyn Fn(*const NSURL)>) {
    running::note(download.retain());
    let Some(old) = CHOOSE.get() else { return };
    if !running::asking() {
        return unsafe { old(this, name, download, answer, file, done) };
    }
    // wry answers at once. Its answer is held back until the user has chosen a place.
    let (url, engine) = (download.retain().url(), done.copy());
    let hold = RcBlock::new(move |place: *const NSURL| {
        if place.is_null() {
            return engine.call((place,));
        }
        let engine = engine.clone();
        running::wait(url.clone(), Box::new(move |path| {
            let place = path.map(|p| NSURL::fileURLWithPath_isDirectory(&NSString::from_str(&p.to_string_lossy()), false));
            engine.call((place.as_ref().map_or(std::ptr::null(), Retained::as_ptr),));
        }));
    });
    unsafe { old(this, name, download, answer, file, &hold) };
}

pub type Operation = Retained<WKDownload>;

impl Transfer for Operation {
    fn url(&self) -> String {
        let address = unsafe { self.originalRequest() }.and_then(|r| r.URL()).and_then(|u| u.absoluteString());
        address.map(|a| a.to_string()).unwrap_or_default()
    }

    fn bytes(&self) -> (u64, u64) {
        let progress = self.progress();
        (progress.completedUnitCount().max(0) as u64, progress.totalUnitCount().max(0) as u64)
    }

    fn stop(&self) {
        unsafe { self.cancel(None) };
    }

    fn asked(&self) -> Option<Asked> {
        let request = unsafe { self.originalRequest() }?;
        let referrer = request.valueForHTTPHeaderField(&NSString::from_str("Referer")).map(|r| r.to_string()).unwrap_or_default();
        Some(Asked { posted: request.HTTPMethod().is_some_and(|m| m.to_string() != "GET"), referrer })
    }
}

/// While a menu is open, the interface lies over the page and is clear next to the menu.
pub const OVERLAY: bool = true;

pub fn uncover(ui: &WebView, tab: Option<&WebView>, hole: Option<[f64; 4]>, _scale: f64, focus: bool) {
    let ui = ui.webview();
    let Some(parent) = (unsafe { ui.superview() }) else { return };
    let over = hole.is_some() && tab.is_some();
    unsafe {
        ui.setValue_forKey(Some(&NSNumber::new_bool(!over)), &NSString::from_str("drawsBackground"));
    }
    let place = if over { NSWindowOrderingMode::Above } else { NSWindowOrderingMode::Below };
    parent.addSubview_positioned_relativeTo(&ui, place, None);
    if over && focus && let Some(window) = ui.window() {
        window.makeFirstResponder(Some(&ui));
    }
}

pub fn tune_tab(view: &WebView, _host: &Host) {
    watch_downloads();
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

/// Loads a page again with everything in it, past what the engine kept.
pub fn reload_all(view: &WebView) {
    unsafe { view.webview().reloadFromOrigin() };
}

/// WebKit lowers the priority of hidden views by itself.
pub fn set_background(_view: &WebView, _background: bool) {}

/// WebKit slows pages down by itself while they are not visible.
pub fn freeze(_view: &WebView) {}

/// Pages follow the window's appearance.
pub fn set_theme(_view: &WebView, _dark: bool) {}

/// The identity of the engine and its cookies for an address, ready for a request.
pub fn identity(view: &WebView, url: &str, done: impl FnOnce(String) + 'static) -> String {
    let (target, done) = (url::Url::parse(url).ok(), Cell::new(Some(done)));
    let handler = RcBlock::new(move |all: NonNull<NSArray<NSHTTPCookie>>| {
        let Some(done) = done.take() else { return };
        // SAFETY: WebKit passes a valid list.
        let all = unsafe { all.as_ref() }.to_vec();
        let fits = |c: &Retained<NSHTTPCookie>| target.as_ref().is_some_and(|t| crate::view::cookie_fits(&c.domain().to_string(), &c.path().to_string(), c.isSecure(), t));
        done(crate::view::cookie_line(all.iter().filter(|c| fits(c)).map(|c| (c.name().to_string(), c.value().to_string()))));
    });
    unsafe { view.webview().configuration().websiteDataStore().httpCookieStore().getAllCookies(&handler) };
    user_agent().unwrap_or_default()
}

/// Only the engine of Windows reports what frames inside other frames load.
pub fn watch_media(_on: bool) {}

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

pub fn addon(addon: &crate::addons::Addon) -> Option<PathBuf> {
    let id = NSString::from_str(&format!("com.ingun.{}", addon.id));
    NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&id)?.path().map(|p| p.to_string().into())
}

/// The apps get the file from the system and find out themselves what to do with it.
pub fn open_with(app: &Path, _option: Option<&str>, target: &str) -> io::Result<()> {
    Command::new("/usr/bin/open").arg("-a").arg(app).arg(target).spawn().map(drop)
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

pub fn capture(view: &WebView, full: bool, sink: Sink) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let webview = view.webview();
    let error_text = |error: *mut NSError| unsafe { error.as_ref() }.map_or("no picture".to_owned(), |e| e.to_string());
    if !full {
        let size = webview.frame().size;
        let done = RcBlock::new(move |image: *mut NSImage, error: *mut NSError| {
            // SAFETY: WebKit passes a valid object or null.
            let png = unsafe { image.as_ref() }.and_then(|i| i.TIFFRepresentation()).and_then(|t| NSBitmapImageRep::imageRepWithData(&t)).and_then(|b| unsafe {
                b.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
            });
            match png {
                Some(png) => {
                    sink.size(size.width, size.height);
                    sink.piece(Piece::Png(png.to_vec()));
                    sink.end();
                }
                None => sink.fail(error_text(error)),
            }
        });
        return unsafe { webview.takeSnapshotWithConfiguration_completionHandler(None, &done) };
    }
    let target = webview.clone();
    let measured = RcBlock::new(move |size: *mut AnyObject, _: *mut NSError| {
        let text = unsafe { size.as_ref() }.and_then(|s| s.downcast_ref::<NSString>()).map(|s| s.to_string()).unwrap_or_default();
        let Some((width, height)) = text.split_once(' ').and_then(|(w, h)| Some((w.parse::<f64>().ok()?, h.parse::<f64>().ok()?))) else {
            return sink.fail("the page is empty".into());
        };
        let height = height.min(capture::TALLEST);
        let sink = sink.clone();
        let done = RcBlock::new(move |data: *mut NSData, error: *mut NSError| match unsafe { data.as_ref() } {
            Some(data) => {
                sink.size(width, height);
                sink.piece(Piece::Pdf(data.to_vec()));
                sink.end();
            }
            None => sink.fail(error_text(error)),
        });
        unsafe {
            let area = WKPDFConfiguration::new(mtm);
            area.setRect(NSRect::new(NSPoint::ZERO, NSSize::new(width, height)));
            target.createPDFWithConfiguration_completionHandler(Some(&area), &done);
        }
    });
    let script = NSString::from_str("document.documentElement.scrollWidth+' '+document.documentElement.scrollHeight");
    unsafe { webview.evaluateJavaScript_completionHandler(&script, Some(&measured)) };
}

/// Turns a PDF into pictures of its pages, at two pixels per point as on Retina screens.
pub fn draw_pdf(pdf: &[u8], add: &mut dyn FnMut(Slice) -> io::Result<()>) -> io::Result<()> {
    const ROWS: usize = 4000;
    let missing = || io::Error::other("the picture could not be made");
    let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(pdf)));
    let document = CGPDFDocument::with_provider(provider.as_deref()).ok_or_else(missing)?;
    for number in 1..=CGPDFDocument::number_of_pages(Some(&document)) {
        let page = CGPDFDocument::page(Some(&document), number).ok_or_else(missing)?;
        let area = CGPDFPage::box_rect(Some(&page), CGPDFBox::MediaBox);
        let (width, total) = ((area.size.width * 2.0).round() as usize, (area.size.height * 2.0).round() as usize);
        let mut top = 0;
        while top < total {
            let rows = ROWS.min(total - top);
            let mut pixels = vec![255_u8; width * rows * 4];
            // SAFETY: the buffer is as large as stated and outlives the context.
            let context = unsafe {
                CGBitmapContextCreate(pixels.as_mut_ptr().cast(), width, rows, 8, width * 4, CGColorSpace::new_device_rgb().as_deref(), CGImageAlphaInfo::NoneSkipLast.0)
            }
            .ok_or_else(missing)?;
            // PDF counts from the bottom.
            CGContext::translate_ctm(Some(&context), 0.0, -((total - top - rows) as f64));
            CGContext::scale_ctm(Some(&context), 2.0, 2.0);
            CGContext::translate_ctm(Some(&context), -area.origin.x, -area.origin.y);
            CGContext::draw_pdf_page(Some(&context), Some(&page));
            drop(context);
            let rgb = pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            add(Slice { width: width as u32, height: rows as u32, rgb })?;
            top += rows;
        }
    }
    Ok(())
}

/// Clipboard managers skip what is marked as concealed.
pub fn write_secret(text: &str) {
    write_clipboard(text);
    NSPasteboard::generalPasteboard().setString_forType(&NSString::new(), &NSString::from_str("org.nspasteboard.ConcealedType"));
}

/// The keychain keeps items behind Touch ID only for signed apps.
/// WebKit keeps no passwords of its own here.
pub fn forget_passwords(_view: &WebView) {}

pub fn forget_device_key() {}

pub fn has_device_key() -> bool {
    false
}

pub fn device_key(_create: bool) -> Result<zeroize::Zeroizing<String>, String> {
    Err("not available".into())
}

pub fn pick_folder(window: &Window, start: &Path) -> Option<PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(start).pick_folder()
}

pub fn default_browser_settings() {
    open_external("x-apple.systempreferences:com.apple.Desktop-Settings.extension");
}

pub fn missing_engine(error: &str) {
    eprintln!("WebKit is unavailable: {error}");
}

/// Only Windows needs this: WebKit has a light viewer of its own.
pub fn take_pdf(_url: &str) -> Option<PathBuf> {
    None
}

pub fn take_filled(_url: &str) -> bool {
    false
}

/// The dialog of macOS has a preview.
pub const OWN_PRINT: bool = false;

pub fn printers() -> Vec<String> {
    Vec::new()
}

pub fn printer(_name: &str) -> serde_json::Value {
    serde_json::json!({})
}

pub fn make_pdf(_view: &WebView, _layout: &crate::app::print::Layout, _path: &Path, done: impl Fn(bool) + 'static) {
    done(false);
}

pub fn print(_name: &str, _order: &crate::app::print::Order, _pages: &[(crate::pdf::Asker, u32, [f64; 2])]) -> Result<(), String> {
    Err("macOS prints by itself".into())
}

pub fn print_dialog(_window: &Window, _name: &str, _pages: Vec<(crate::pdf::Asker, u32, [f64; 2])>) {}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_place(window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(folder).set_file_name(name).save_file()
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_target(window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_parent(window).set_directory(folder).set_file_name(name).add_filter("PDF", &["pdf"]).save_file()
}
