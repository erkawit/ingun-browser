//! Linux is used for development and automated tests.

use crate::{Msg, Proxy, Source, block, capture::{Piece, Sink, Slice}, keys, running::{self, Asked, Transfer}, store::Settings, view::Host};
use gtk::{gdk, gio, glib, glib::translate::ToGlibPtr, prelude::*};
use muda::ContextMenu;
use std::{cell::{Cell, RefCell}, ffi::CString, path::{Path, PathBuf}, process::Command, ptr, rc::Rc};
use tao::{platform::unix::WindowExtUnix, window::Window};
use webkit2gtk::{CookieManagerExt, DownloadExt, SettingsExt, URIRequestExt, URIResponseExt, WebContextExt, WebViewExt, WebsiteDataManagerExt};
use webkit2gtk_sys as ffi;
use wry::{NewWindowOpener, NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

thread_local! {
    static FILTER: Cell<*mut ffi::WebKitUserContentFilter> = const { Cell::new(ptr::null_mut()) };
    static WATCHED: RefCell<Vec<webkit2gtk::WebContext>> = const { RefCell::new(Vec::new()) };
}

pub fn configure<'a>(builder: WebViewBuilder<'a>, _host: &Host, _ui: bool) -> WebViewBuilder<'a> {
    builder
}

pub fn configure_popup<'a>(builder: WebViewBuilder<'a>, opener: &NewWindowOpener) -> WebViewBuilder<'a> {
    builder.with_related_view(opener.webview.clone())
}

pub fn popup_response(view: &WebView) -> NewWindowResponse {
    NewWindowResponse::Create { webview: view.webview() }
}

/// The engine's own identity is a full browser's.
pub fn user_agent() -> Option<String> {
    None
}

pub fn popup_allowed() -> bool {
    true
}

pub fn hook(view: &WebView, source: Source, proxy: &Proxy) {
    let Source::Tab(id) = source else { return };
    let webview = view.webview();
    webview.set_widget_name("tab");
    if let Some(context) = webview.context()
        && !WATCHED.with_borrow(|w| w.contains(&context))
    {
        context.connect_download_started(|_, download| running::note(download.clone()));
        WATCHED.with_borrow_mut(|w| w.push(context));
    }
    let send = |msg: Msg, proxy: &Proxy| {
        let _ = proxy.send_event(msg);
    };
    let p = proxy.clone();
    webview.connect_uri_notify(move |w| send(Msg::Url(id, w.uri().map(String::from).unwrap_or_default()), &p));
    let p = proxy.clone();
    webview.connect_is_playing_audio_notify(move |_| send(Msg::Audio(id), &p));
    let p = proxy.clone();
    webview.connect_close(move |_| send(Msg::CloseTab(id), &p));
    let p = proxy.clone();
    webview.connect_web_process_terminated(move |_, _| send(Msg::Crashed(id), &p));
    let p = proxy.clone();
    webview.connect_enter_fullscreen(move |_| {
        send(Msg::Fullscreen(id, true), &p);
        true
    });
    let p = proxy.clone();
    webview.connect_leave_fullscreen(move |_| {
        send(Msg::Fullscreen(id, false), &p);
        true
    });
}

pub fn tune_tab(view: &WebView, _host: &Host) {
    if let Some(settings) = WebViewExt::settings(&view.webview()) {
        settings.set_javascript_can_open_windows_automatically(false);
    }
}

pub fn prepare_filter(settings: &Settings, proxy: &Proxy) {
    if !settings.block {
        FILTER.set(ptr::null_mut());
        let _ = proxy.send_event(Msg::FilterReady);
        return;
    }
    unsafe extern "C" fn saved(store: *mut glib::gobject_ffi::GObject, result: *mut gio::ffi::GAsyncResult, data: glib::ffi::gpointer) {
        // SAFETY: `data` is the box made below, and GIO calls this once.
        unsafe {
            let proxy = Box::from_raw(data.cast::<Proxy>());
            let mut error = ptr::null_mut();
            let filter = ffi::webkit_user_content_filter_store_save_finish(store.cast(), result, &mut error);
            if filter.is_null() {
                eprintln!("ad blocking unavailable: {}", glib::translate::from_glib_full::<_, glib::Error>(error));
            }
            FILTER.set(filter);
            let _ = proxy.send_event(Msg::FilterReady);
        }
    }
    let path = CString::new(crate::data_dir().join("filters").to_string_lossy().into_owned()).unwrap_or_default();
    let rules = glib::Bytes::from_owned(block::webkit_rules(&settings.block_off));
    unsafe {
        let store = ffi::webkit_user_content_filter_store_new(path.as_ptr());
        ffi::webkit_user_content_filter_store_save(
            store,
            c"ingun".as_ptr(),
            rules.to_glib_none().0,
            ptr::null_mut(),
            Some(saved),
            Box::into_raw(Box::new(proxy.clone())).cast(),
        );
    }
}

pub fn apply_filter(view: &WebView) {
    let Some(manager) = view.webview().user_content_manager() else { return };
    unsafe {
        ffi::webkit_user_content_manager_remove_all_filters(manager.to_glib_none().0);
        if !FILTER.get().is_null() {
            ffi::webkit_user_content_manager_add_filter(manager.to_glib_none().0, FILTER.get());
        }
    }
}

pub fn set_background(_view: &WebView, _background: bool) {}

pub fn freeze(_view: &WebView) {}

pub type Operation = webkit2gtk::Download;

impl Transfer for Operation {
    fn url(&self) -> String {
        self.request().and_then(|r| r.uri()).map(String::from).unwrap_or_default()
    }

    fn bytes(&self) -> (u64, u64) {
        (self.received_data_length(), self.response().map_or(0, |r| r.content_length()))
    }

    fn stop(&self) {
        self.cancel();
    }

    fn kind(&self) -> String {
        self.response().and_then(|r| r.mime_type()).map(String::from).unwrap_or_default()
    }

    fn asked(&self) -> Option<Asked> {
        let request = self.request()?;
        let referrer = request.http_headers().and_then(|h| h.one("Referer")).map(String::from).unwrap_or_default();
        Some(Asked { posted: request.http_method().is_some_and(|m| m != "GET"), referrer })
    }
}

/// Menus of the interface push the page down.
pub const OVERLAY: bool = false;

pub fn uncover(_ui: &WebView, _tab: Option<&WebView>, _hole: Option<[f64; 4]>, _scale: f64, _focus: bool) {}

pub fn set_theme(_view: &WebView, dark: bool) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(dark);
    }
}

/// The identity of the engine and its cookies for an address, ready for a request.
pub fn identity(view: &WebView, url: &str, done: impl FnOnce(String) + 'static) -> String {
    let webview = view.webview();
    match webview.website_data_manager().and_then(|m| WebsiteDataManagerExt::cookie_manager(&m)) {
        Some(manager) => manager.cookies(url, gio::Cancellable::NONE, move |found| {
            let pairs = found.unwrap_or_default().into_iter().filter_map(|mut c| Some((c.name()?.to_string(), c.value()?.to_string())));
            done(crate::view::cookie_line(pairs));
        }),
        None => done(String::new()),
    }
    WebViewExt::settings(&webview).and_then(|s| s.user_agent()).map(String::from).unwrap_or_default()
}

/// Only the engine of Windows reports what frames inside other frames load.
pub fn watch_media(_on: bool) {}

pub fn is_playing(view: &WebView) -> bool {
    view.webview().is_playing_audio()
}

pub fn set_muted(view: &WebView, muted: bool) {
    view.webview().set_is_muted(muted);
}

/// Puts the views in a scroller so that their size requests do not stop the window from shrinking.
pub fn prepare_window(host: &Rc<Host>) {
    let scroller = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    scroller.set_policy(gtk::PolicyType::External, gtk::PolicyType::External);
    scroller.add(&host.fixed);
    if let Some(container) = host.window.default_vbox() {
        container.pack_start(&scroller, true, true, 0);
        container.show_all();
    }
    let (proxy, id) = (host.proxy.clone(), host.id);
    host.window.gtk_window().connect_key_press_event(move |window, event| {
        let state = event.state();
        let mods = keys::Mods {
            ctrl: state.contains(gdk::ModifierType::CONTROL_MASK),
            shift: state.contains(gdk::ModifierType::SHIFT_MASK),
            alt: state.contains(gdk::ModifierType::MOD1_MASK),
        };
        let found = key_name(u32::from(event.hardware_keycode())).and_then(|k| keys::lookup(mods, &k).map(|c| (k, c)));
        let Some((key, command)) = found else { return false.into() };
        let in_page = window.focused_widget().is_some_and(|w| w.widget_name() == "tab");
        let soft = in_page && keys::page_first(&command, &key);
        let source = Source::Ui(id);
        let _ = proxy.send_event(if soft { Msg::SoftKey(source, command, 0) } else { Msg::Key(source, command) });
        (!soft).into()
    });
}

/// Reads the key in the first keyboard layout, so shortcuts also work while typing Thai.
fn key_name(code: u32) -> Option<String> {
    let (value, ..) = gdk::Keymap::for_display(&gdk::Display::default()?)?.translate_keyboard_state(code, gdk::ModifierType::empty(), 0)?;
    let name = gdk::keys::Key::from(value).name()?.to_lowercase();
    Some(match name.strip_prefix("kp_").unwrap_or(&name) {
        "page_up" | "prior" => "pageup".into(),
        "page_down" | "next" => "pagedown".into(),
        "equal" | "add" => "plus".into(),
        "subtract" => "minus".into(),
        other => other.into(),
    })
}

pub fn show_menu(window: &Window, menu: &muda::Menu) {
    menu.show_context_menu_for_gtk_window(window.gtk_window().upcast_ref(), None);
}

pub fn open_external(target: &str) {
    let _ = Command::new("xdg-open").arg(target).spawn();
}

pub fn reveal(path: &Path) {
    if let Some(folder) = path.parent() {
        open_external(&folder.to_string_lossy());
    }
}

/// Only IngUn Downloader has a Linux version. The tests put stand-ins in a folder.
pub fn addon(addon: &crate::addons::Addon) -> Option<PathBuf> {
    if addon.id == "downloader" && !cfg!(feature = "testing") {
        return ["/usr/bin".into(), dirs::home_dir()?.join(".local/bin")].iter().map(|d: &PathBuf| d.join("ingun-downloader")).find(|p| p.is_file());
    }
    let folder = std::env::var_os("INGUN_ADDONS").filter(|_| cfg!(feature = "testing"))?;
    Some(Path::new(&folder).join(addon.id)).filter(|p| p.is_file())
}

pub fn open_with(app: &Path, option: Option<&str>, target: &str) -> std::io::Result<()> {
    Command::new(app).args(option).arg(target).spawn().map(drop)
}

pub fn read_clipboard() -> Option<String> {
    gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).wait_for_text().map(String::from).filter(|t| !t.is_empty())
}

pub fn write_clipboard(text: &str) {
    gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(text);
}

pub fn capture(view: &WebView, full: bool, sink: Sink) {
    use webkit2gtk::{SnapshotOptions, SnapshotRegion};
    let region = if full { SnapshotRegion::FullDocument } else { SnapshotRegion::Visible };
    view.webview().snapshot(region, SnapshotOptions::NONE, gio::Cancellable::NONE, move |result| {
        let picture = result.map_err(|e| e.to_string()).and_then(|s| {
            let mut image = cairo::ImageSurface::try_from(s).map_err(|_| "not a picture".to_owned())?;
            let (width, height, stride) = (image.width() as u32, image.height() as u32, image.stride() as usize);
            let data = image.data().map_err(|e| e.to_string())?;
            let rgb = data.chunks_exact(stride).flat_map(|row| row[..width as usize * 4].chunks_exact(4)).flat_map(|p| [p[2], p[1], p[0]]).collect();
            Ok(Slice { width, height, rgb })
        });
        match picture {
            Ok(slice) => {
                sink.size(f64::from(slice.width), f64::from(slice.height));
                sink.piece(Piece::Rgb(slice));
                sink.end();
            }
            Err(e) => sink.fail(e),
        }
    });
}

pub fn write_secret(text: &str) {
    write_clipboard(text);
}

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
    let dialog = gtk::FileChooserNative::new(None, Some(window.gtk_window()), gtk::FileChooserAction::SelectFolder, None, None);
    dialog.set_current_folder(start);
    (dialog.run() == gtk::ResponseType::Accept).then(|| dialog.filename()).flatten()
}

pub fn default_browser_settings() {}

pub fn missing_engine(error: &str) {
    eprintln!("WebKitGTK is unavailable: {error}");
}

/// Only Windows needs this: WebKit has a light viewer of its own.
pub fn take_pdf(_url: &str) -> Option<PathBuf> {
    None
}

pub fn take_filled(_url: &str) -> bool {
    false
}

/// Without printers the development build only goes through the motions.
pub const OWN_PRINT: bool = true;

pub fn printers() -> Vec<String> {
    vec!["Test".into()]
}

pub fn printer(_name: &str) -> serde_json::Value {
    serde_json::json!({"papers": [[9, "A4", 210.0, 297.0], [11, "A5", 148.0, 210.0]], "paper": 9, "color": true, "colored": true, "duplex": true, "sides": 1, "edges": [4.0, 4.0, 4.0, 4.0], "ready": true})
}

pub fn make_pdf(_view: &WebView, _layout: &crate::app::print::Layout, _path: &Path, done: impl Fn(bool) + 'static) {
    done(false);
}

pub fn print(_name: &str, _order: &crate::app::print::Order, pages: &[(crate::pdf::Asker, u32, [f64; 2])]) -> Result<(), String> {
    let ask = |page: &u32| serde_json::json!({"do": "print", "page": page, "width": 600, "height": 800, "top": 400, "rows": 100, "turn": false});
    if pages.iter().all(|(asker, page, _)| asker.ask(ask(page)).len() == 600 * 100 * 4) { Ok(()) } else { Err("a page is missing".into()) }
}

pub fn print_dialog(_window: &Window, _name: &str, _pages: Vec<(crate::pdf::Asker, u32, [f64; 2])>) {}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_place(_window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    Some(crate::view::free_path(folder, name))
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_target(_window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    Some(crate::view::free_path(folder, name))
}

/// The development build has no sandbox for PDF files.
#[cfg_attr(not(has_pdfium), allow(dead_code))]
pub fn drop_rights() -> Result<(), String> {
    Ok(())
}
