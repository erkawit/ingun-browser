//! WebKitGTK and GTK.

use crate::{Msg, Proxy, Source, TabId, block, capture::{Piece, Sink, Slice}, keys, pdf::Asker, running::{self, Asked, Transfer}, store::Settings, view::{self, Host}};
use gtk::{gdk, gio, glib, glib::translate::{IntoGlib, ToGlibPtr}, prelude::*};
use muda::ContextMenu;
use std::{cell::{Cell, RefCell}, ffi::CString, io, path::{Path, PathBuf}, process::{Command, Stdio}, ptr, rc::{Rc, Weak}};
use tao::{platform::unix::WindowExtUnix, window::Window};
use webkit2gtk::{CookieManagerExt, DownloadExt, PolicyDecisionExt, ResponsePolicyDecisionExt, SettingsExt, URIRequestExt, URIResponseExt, WebContextExt, WebViewExt, WebsiteDataManagerExt};
use webkit2gtk_sys as ffi;
use wry::{NewWindowOpener, NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

thread_local! {
    static FILTER: Cell<*mut ffi::WebKitUserContentFilter> = const { Cell::new(ptr::null_mut()) };
    static WATCHED: RefCell<Vec<glib::WeakRef<webkit2gtk::WebContext>>> = const { RefCell::new(Vec::new()) };
    static HOSTS: RefCell<Vec<Weak<Host>>> = const { RefCell::new(Vec::new()) };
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

/// Starts the widget name of a tab's view, which ends with the number of the tab.
const TAB: &str = "tab-";

/// Has the engine keep pages in a sandbox, where bubblewrap can make one. Without that, WebKit would end the app.
/// Call it before anything else runs.
pub fn protect() {
    let works = Command::new("bwrap").args(["--unshare-user", "--unshare-pid", "--ro-bind", "/", "/", "--proc", "/proc", "--dev", "/dev", "true"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    let helper = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("xdg-dbus-proxy").is_file()));
    if works && helper {
        // SAFETY: no other thread is there yet.
        unsafe { std::env::set_var("WEBKIT_FORCE_SANDBOX", "1") };
    } else {
        eprintln!("pages run without a sandbox, because bubblewrap or xdg-dbus-proxy does not work here");
    }
}

pub fn hook(view: &WebView, source: Source, proxy: &Proxy) {
    let Source::Tab(id) = source else { return };
    let webview = view.webview();
    webview.set_widget_name(&format!("{TAB}{id}"));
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
    // Without this, a file that the engine cannot show ends in an empty page, unless its server asks for it to be saved.
    webview.connect_decide_policy(|_, decision, kind| {
        let answer = decision.dynamic_cast_ref::<webkit2gtk::ResponsePolicyDecision>().filter(|_| kind == webkit2gtk::PolicyDecisionType::Response);
        let save = answer.is_some_and(|a| a.is_main_frame_main_resource() && !a.is_mime_type_supported());
        if save {
            decision.download();
        }
        save
    });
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

pub fn tune_tab(view: &WebView, host: &Rc<Host>) {
    let webview = view.webview();
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_javascript_can_open_windows_automatically(false);
    }
    HOSTS.with_borrow_mut(|hosts| {
        hosts.retain(|h| h.strong_count() > 0);
        if !hosts.iter().any(|h| h.as_ptr() == Rc::as_ptr(host)) {
            hosts.push(Rc::downgrade(host));
        }
    });
    let Some(context) = webview.context() else { return };
    let new = WATCHED.with_borrow_mut(|watched| {
        watched.retain(|w| w.upgrade().is_some());
        let new = !watched.iter().any(|w| w.upgrade().as_ref() == Some(&context));
        if new {
            watched.push(context.downgrade());
        }
        new
    });
    if new {
        context.connect_download_started(|_, download| watch_download(download));
    }
}

/// wry wants to know the place of a file at once, and reports each download once for every tab. So this takes its part.
/// It cannot be told to leave downloads alone, so what it has connected goes. What it connects for later tabs comes after
/// the answer given here and is not asked.
fn watch_download(download: &webkit2gtk::Download) {
    let Some(host) = HOSTS.with_borrow(|hosts| hosts.iter().find_map(Weak::upgrade)) else { return download.cancel() };
    running::note(download.clone());
    let tab = download.web_view().and_then(|v| v.widget_name().strip_prefix(TAB)?.parse::<TabId>().ok()).unwrap_or(0);
    // SAFETY: the download is alive, and the signal is one of its class.
    unsafe {
        use glib::gobject_ffi::{G_SIGNAL_MATCH_ID, g_signal_handlers_disconnect_matched, g_signal_lookup};
        let signal = g_signal_lookup(c"decide-destination".as_ptr(), webkit2gtk::Download::static_type().into_glib());
        g_signal_handlers_disconnect_matched(download.as_ptr().cast(), G_SIGNAL_MATCH_ID, signal, 0, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
    }
    let (place, failed) = (Rc::new(RefCell::new(None::<PathBuf>)), Rc::new(Cell::new(false)));
    let (proxy, folder, chosen) = (host.proxy.clone(), host.download_dir.borrow().clone(), place.clone());
    download.connect_decide_destination(move |download, suggested| {
        let url = download.url();
        let name = view::download_name(Path::new(suggested), &url);
        let path = if running::asking() { folder.join(name) } else { view::free_path(&folder, &name) };
        if running::asking() {
            // The engine holds the download until it has a place.
            let (download, chosen) = (download.clone(), chosen.clone());
            running::wait(url.clone(), Box::new(move |path| match path {
                Some(path) => {
                    *chosen.borrow_mut() = Some(path.to_owned());
                    download.set_destination(&path.to_string_lossy());
                }
                None => download.cancel(),
            }));
        } else {
            *chosen.borrow_mut() = Some(path.clone());
            download.set_destination(&path.to_string_lossy());
        }
        let _ = proxy.send_event(Msg::DownloadStart { tab, id: view::new_download_id(), url, path });
        true
    });
    let bad = failed.clone();
    download.connect_failed(move |_, _| bad.set(true));
    let proxy = host.proxy.clone();
    download.connect_finished(move |download| {
        let ok = !failed.get();
        let _ = proxy.send_event(Msg::DownloadEnd { url: download.url(), path: place.borrow().clone().filter(|_| ok), ok });
    });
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

/// Loads a page again with everything in it, past what the engine kept.
pub fn reload_all(view: &WebView) {
    view.webview().reload_bypass_cache();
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
        let in_page = window.focused_widget().is_some_and(|w| w.widget_name().starts_with(TAB));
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
    // Waited for, so that it leaves no dead process behind.
    if let Ok(mut child) = Command::new("xdg-open").arg(target).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// Has the file manager show a file. Those that cannot mark one just open its folder.
pub fn reveal(path: &Path) {
    let shown = url::Url::from_file_path(path).ok().and_then(|url| {
        let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
        let place = "/org/freedesktop/FileManager1";
        bus.call_sync(Some("org.freedesktop.FileManager1"), place, "org.freedesktop.FileManager1", "ShowItems", Some(&(vec![url.as_str()], "").to_variant()), None, gio::DBusCallFlags::NONE, 3000, gio::Cancellable::NONE).ok()
    });
    if shown.is_some() {
        return;
    }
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

/// There is no page of settings that all desktops share, so this makes the change itself. It needs the menu entry that
/// the packages and `install.sh` add.
pub fn make_default_browser() -> bool {
    Command::new("xdg-settings").args(["set", "default-web-browser", "ingun-browser.desktop"]).status().is_ok_and(|s| s.success())
}

pub fn missing_engine(error: &str) {
    eprintln!("WebKitGTK is unavailable: {error}");
    let text = "IngUn Browser เปิดไม่ได้ เพราะ WebKitGTK ในเครื่องนี้ไม่ทำงาน\n\nIngUn Browser cannot start, because WebKitGTK does not work on this computer.";
    let dialog = gtk::MessageDialog::new(gtk::Window::NONE, gtk::DialogFlags::empty(), gtk::MessageType::Error, gtk::ButtonsType::Close, text);
    dialog.set_title("IngUn Browser");
    dialog.run();
}

/// Only Windows needs this: WebKit has a light viewer of its own.
pub fn take_pdf(_url: &str) -> Option<PathBuf> {
    None
}

pub fn take_filled(_url: &str) -> bool {
    false
}

/// The dialog of GTK prints, and has a preview. The tests go through the motions of the app's own page without a printer.
pub const OWN_PRINT: bool = cfg!(feature = "testing");

pub fn printers() -> Vec<String> {
    vec!["Test".into()]
}

pub fn printer(_name: &str) -> serde_json::Value {
    serde_json::json!({"papers": [[9, "A4", 210.0, 297.0], [11, "A5", 148.0, 210.0]], "paper": 9, "color": true, "colored": true, "duplex": true, "sides": 1, "edges": [4.0, 4.0, 4.0, 4.0], "ready": true})
}

pub fn make_pdf(_view: &WebView, _layout: &crate::app::print::Layout, _path: &Path, done: impl Fn(bool) + 'static) {
    done(false);
}

pub fn print(_name: &str, _order: &crate::app::print::Order, pages: &[Page]) -> Result<(), String> {
    let ask = |page: &u32| serde_json::json!({"do": "print", "page": page, "width": 600, "height": 800, "top": 400, "rows": 100, "turn": false});
    if pages.iter().all(|(asker, page, _)| asker.ask(ask(page)).len() == 600 * 100 * 4) { Ok(()) } else { Err("a page is missing".into()) }
}

/// A page of a PDF file and its size in points.
pub type Page = (Asker, u32, [f64; 2]);

/// The print dialog of GTK for the pages of a PDF file.
pub fn print_dialog(window: &Window, name: &str, pages: Vec<Page>) {
    const DOTS: f64 = 300.0;
    if pages.is_empty() {
        return;
    }
    let work = gtk::PrintOperation::new();
    work.set_job_name(name);
    work.set_n_pages(pages.len() as i32);
    work.set_unit(gtk::Unit::Points);
    let sizes: Vec<[f64; 2]> = pages.iter().map(|(_, _, size)| *size).collect();
    work.connect_request_page_setup(move |_, _, index, setup| {
        let [w, h] = sizes[index as usize];
        setup.set_orientation(if w > h { gtk::PageOrientation::Landscape } else { gtk::PageOrientation::Portrait });
    });
    work.connect_draw_page(move |work, context, index| {
        let (asker, page, [w, h]) = &pages[index as usize];
        // Pages that do not fit get smaller, and all are in the middle.
        let fit = (context.width() / w).min(context.height() / h).min(1.0);
        let dots = (DOTS / 72.0 * fit).min(10_000.0 / w.max(*h));
        let (width, height) = ((w * dots).round().max(1.0) as i32, (h * dots).round().max(1.0) as i32);
        let pixels = asker.ask(serde_json::json!({"do": "print", "page": page, "width": width, "height": height, "top": 0, "rows": height, "turn": false}));
        let picture = cairo::ImageSurface::create_for_data(pixels, cairo::Format::Rgb24, width, height, width * 4);
        let Some(cairo) = context.cairo_context() else { return work.cancel() };
        let drawn = picture.map_err(|e| e.to_string()).and_then(|picture| {
            cairo.translate((context.width() - w * fit) / 2.0, (context.height() - h * fit) / 2.0);
            cairo.scale(w * fit / f64::from(width), h * fit / f64::from(height));
            cairo.set_source_surface(&picture, 0.0, 0.0).and_then(|()| cairo.paint()).map_err(|e| e.to_string())
        });
        if let Err(e) = drawn {
            eprintln!("could not print a page: {e}");
            work.cancel();
        }
    });
    if let Err(e) = work.run(gtk::PrintOperationAction::PrintDialog, Some(window.gtk_window())) {
        eprintln!("could not print: {e}");
    }
}

fn pick_file(window: &Window, folder: &Path, name: &str, pattern: Option<&str>) -> Option<PathBuf> {
    let dialog = gtk::FileChooserNative::new(None, Some(window.gtk_window()), gtk::FileChooserAction::Save, None, None);
    dialog.set_do_overwrite_confirmation(true);
    dialog.set_current_folder(folder);
    dialog.set_current_name(name);
    if let Some(pattern) = pattern {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(pattern));
        filter.add_pattern(pattern);
        dialog.add_filter(filter);
    }
    (dialog.run() == gtk::ResponseType::Accept).then(|| dialog.filename()).flatten()
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_place(window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    pick_file(window, folder, name, None)
}

#[cfg_attr(feature = "testing", allow(dead_code))]
pub fn pick_target(window: &Window, folder: &Path, name: &str) -> Option<PathBuf> {
    pick_file(window, folder, name, Some("*.pdf"))
}

/// Lets the PDF process only calculate, use its pipes and read files, which it needs for fonts. All else fails,
/// such as writing files, starting programs and the network, so what it reads cannot leave it.
#[cfg_attr(not(has_pdfium), allow(dead_code))]
pub fn drop_rights() -> io::Result<()> {
    use libc::{BPF_ABS, BPF_ALU, BPF_AND, BPF_JEQ, BPF_JMP, BPF_K, BPF_LD, BPF_RET, BPF_W, SECCOMP_RET_ALLOW, SECCOMP_RET_ERRNO, SECCOMP_RET_KILL_PROCESS};
    #[cfg(target_arch = "x86_64")]
    const MACHINE: u32 = 0xc000_003e;
    #[cfg(target_arch = "aarch64")]
    const MACHINE: u32 = 0xc000_00b7;
    const ALLOWED: &[libc::c_long] = &[
        libc::SYS_read, libc::SYS_readv, libc::SYS_pread64, libc::SYS_write, libc::SYS_writev, libc::SYS_close, libc::SYS_lseek, libc::SYS_fstat,
        libc::SYS_newfstatat, libc::SYS_statx, libc::SYS_getdents64, libc::SYS_mmap, libc::SYS_munmap, libc::SYS_mremap, libc::SYS_mprotect,
        libc::SYS_madvise, libc::SYS_brk, libc::SYS_futex, libc::SYS_clock_gettime, libc::SYS_getrandom, libc::SYS_sched_yield, libc::SYS_rt_sigreturn,
        libc::SYS_rt_sigaction, libc::SYS_rt_sigprocmask, libc::SYS_sigaltstack, libc::SYS_exit, libc::SYS_exit_group,
    ];
    const WRITING: libc::c_int = libc::O_WRONLY | libc::O_RDWR | libc::O_CREAT | libc::O_TRUNC;
    // Offsets in `seccomp_data`: the number of the call, the machine, and the third argument.
    let (number, arch, flags) = (0, 4, 32);
    let line = |code: u32, k: u32, jt: u8, jf: u8| libc::sock_filter { code: code as u16, jt, jf, k };
    let load = |at: u32| line(BPF_LD | BPF_W | BPF_ABS, at, 0, 0);
    let equal = |to: u32, yes: u8, no: u8| line(BPF_JMP | BPF_JEQ | BPF_K, to, yes, no);
    let end = |what: u32| line(BPF_RET | BPF_K, what, 0, 0);
    let refuse = SECCOMP_RET_ERRNO | libc::EPERM as u32;
    let mut lines = vec![load(arch), equal(MACHINE, 1, 0), end(SECCOMP_RET_KILL_PROCESS), load(number)];
    for call in ALLOWED {
        lines.extend([equal(*call as u32, 0, 1), end(SECCOMP_RET_ALLOW)]);
    }
    lines.extend([
        equal(libc::SYS_openat as u32, 1, 0), end(refuse),
        load(flags), line(BPF_ALU | BPF_AND | BPF_K, WRITING as u32, 0, 0), equal(0, 0, 1), end(SECCOMP_RET_ALLOW), end(refuse),
    ]);
    let program = libc::sock_fprog { len: lines.len() as u16, filter: lines.as_mut_ptr() };
    // SAFETY: the program outlives the calls, which copy it.
    let done = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0 && libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &raw const program) == 0 };
    if done { Ok(()) } else { Err(io::Error::last_os_error()) }
}
