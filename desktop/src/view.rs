//! Creates the web views for the interface and for tabs.

use crate::{Msg, Proxy, Source, TabId, WinId, address, block, crime, pdf, platform, running, store};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicU32, AtomicU64, Ordering},
};
use tao::window::Window;
use wry::{
    NewWindowResponse, PageLoadEvent, PermissionResponse, Rect, WebContext, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize},
    http::{HeaderMap, HeaderValue, Response, header::CACHE_CONTROL},
};

/// Opens Ctrl/Cmd/middle clicks in a new tab. The size marks the tab as a background tab,
/// because the engines do not report how a new window was requested.
///
/// It also notes what the app asks about later: whether the page used the last shortcut itself, and
/// which fields the user changed. Comparing with `defaultValue` does not work, because frameworks such as
/// React hide changes from it and other pages set fields by script.
const PAGE_SCRIPT: &str = r"(()=>{let k=null;const f=new Set,open=window.open;
addEventListener('keydown',e=>{if(/^(Control|Shift|Alt|Meta)$/.test(e.key))return;
const r=k={t:Date.now(),p:2};setTimeout(()=>r.p=e.defaultPrevented?1:0)},true);
addEventListener('input',e=>{const t=e.composedPath()[0];if(e.isTrusted&&t.type!=='search')f.add(t)},true);
addEventListener('submit',()=>f.clear());
Object.defineProperty(window,'__ingun',{value:Object.freeze({
key(){const r=k&&Date.now()-k.t<600?k.p:2;if(r!==2)k=null;return r},
typed(){for(const e of f)if(e.isConnected&&String(e.value===undefined?e.textContent:e.value).trim())return true;return false}})});
const h=e=>{
if(!e.isTrusted||e.defaultPrevented||!(e.button===1||(e.button===0&&(e.ctrlKey||e.metaKey))))return;
const a=e.composedPath().find(n=>n.tagName==='A'&&n.href);
if(!a||!/^https?:/.test(a.href))return;
e.preventDefault();open.call(window,a.href,'_blank','noopener'+(e.shiftKey?'':',width=101,height=103'))};
addEventListener('click',h);addEventListener('auxclick',h)})()";
/// Notices logins, so that the app can offer to save them. It reports a password field, the name typed
/// in the first step of a two-step login, and the login itself when the user sends it.
const LOGIN_SCRIPT: &str = concat!("(", include_str!("../../shared/login.js"), ")(o=>window.ipc.postMessage(JSON.stringify(o)))");
/// Whether the login form is still there.
pub const LOGIN_LEFT_SCRIPT: &str = "[...document.querySelectorAll('input[type=password]')].some(e=>e.offsetWidth>0)";
/// Fills a login in the way that a person's typing does, so that frameworks such as React notice.
pub const FILL_SCRIPT: &str = include_str!("../../shared/fill.js");
/// Notices the videos in a page and in its frames, to offer them for IngUn Downloader. Only WebKit takes messages from frames.
const MEDIA_SCRIPT: &str = concat!("{const s=window===top?window.ipc:window.webkit?.messageHandlers?.ipc;if(s)(", include_str!("../../shared/media.js"), ")(o=>s.postMessage(JSON.stringify(o)))}");
/// Hides gambling advertisements. The property is how the app turns that on and off for the page.
fn ads_script(blocking: &str) -> String {
    let (words, script) = (block::gambling_words(), include_str!("../../shared/gambling.js"));
    format!(
        "(()=>{{const s={blocking},h=location.hostname;Object.defineProperty(window,'__ingunAds',{{value:({script})('{words}',\
         s.on&&!s.off.some(d=>h===d||h.endsWith('.'+d)))}})}})()"
    )
}
pub fn ads(on: bool) -> String {
    format!("window.__ingunAds&&__ingunAds({on})")
}
/// Lets the tests see what fails in a page.
#[cfg(feature = "testing")]
const ERROR_SCRIPT: &str = r"window.__errors=[];addEventListener('error',e=>__errors.push(String(e.message||'failed: '+(e.target.src||e.target.href)).slice(0,200)),true);
addEventListener('unhandledrejection',e=>__errors.push('rejected: '+String(e.reason).slice(0,200)));
addEventListener('securitypolicyviolation',e=>__errors.push('csp: '+e.violatedDirective+' '+e.blockedURI));
{const old=console.error;console.error=(...a)=>{__errors.push('console: '+a.map(String).join(' ').slice(0,200));old.apply(console,a)}}";
const BACKGROUND_SIZE: (f64, f64) = (101.0, 103.0);

static NEXT_TAB: AtomicU32 = AtomicU32::new(1);
static NEXT_DOWNLOAD: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Views made for pages that called window.open, waiting for the app to give them a tab.
    static ADOPTABLE: RefCell<Vec<(TabId, WebView)>> = const { RefCell::new(Vec::new()) };
}

pub fn new_tab_id() -> TabId {
    NEXT_TAB.fetch_add(1, Ordering::Relaxed)
}

pub fn new_download_id() -> u64 {
    NEXT_DOWNLOAD.fetch_add(1, Ordering::Relaxed) + store::now() * 1000
}

pub fn take_adopted(id: TabId) -> Option<WebView> {
    ADOPTABLE.with_borrow_mut(|v| v.iter().position(|(i, _)| *i == id).map(|i| v.swap_remove(i).1))
}

/// What a window's web views share. Views keep it alive through their callbacks.
pub struct Host {
    pub window: Window,
    pub id: WinId,
    pub private: bool,
    pub proxy: Proxy,
    pub context: Rc<RefCell<WebContext>>,
    pub save_passwords: Cell<bool>,
    /// The engine may remember what was typed in forms.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub keep_forms: Cell<bool>,
    /// Whether advertisements are blocked and the sites where they are not, as JSON for the pages.
    pub blocking: RefCell<String>,
    pub dark: Cell<bool>,
    pub download_dir: RefCell<PathBuf>,
    /// Where tabs go, in logical pixels.
    pub area: Cell<Rect>,
    #[cfg(target_os = "linux")]
    pub fixed: gtk::Fixed,
}

impl Host {
    pub fn size(&self) -> (f64, f64) {
        let size: LogicalSize<f64> = self.window.inner_size().to_logical(self.window.scale_factor());
        (size.width, size.height)
    }

    fn build(&self, builder: WebViewBuilder) -> wry::Result<WebView> {
        #[cfg(target_os = "linux")]
        return wry::WebViewBuilderExtUnix::build_gtk(builder, &self.fixed);
        #[cfg(not(target_os = "linux"))]
        builder.build_as_child(&self.window)
    }
}

pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new(w.max(1.0), h.max(1.0)).into() }
}

pub fn build_ui(host: &Rc<Host>) -> wry::Result<WebView> {
    let (w, h) = host.size();
    let (proxy, id, drops) = (host.proxy.clone(), host.id, host.proxy.clone());
    let mut context = host.context.borrow_mut();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_asynchronous_custom_protocol("ingun".into(), move |_, request, responder| {
            let path = request.uri().path();
            if path.starts_with("/pdf/") {
                return pdf::picture(path, request.uri().query().unwrap_or_default(), move |png| {
                    let answer = Response::builder().status(if png.is_empty() { 404 } else { 200 });
                    if let Ok(answer) = answer.header("Content-Type", "image/png").header("Cache-Control", "no-store").body(png) {
                        responder.respond(answer);
                    }
                });
            }
            if let Some(place) = path.strip_prefix("/drop/") {
                let (tab, at) = place.split_once('/').map(|(t, a)| (t.parse(), a.parse())).unwrap_or((Ok(0), Ok(0)));
                let query = url::form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes());
                let name = query.into_iter().find(|(k, _)| k == "name").map(|(_, v)| v.into_owned()).unwrap_or_default();
                let kept = pdf::keep(&name, request.body());
                let _ = drops.send_event(Msg::PdfDropped(tab.unwrap_or(0), kept, at.unwrap_or(0)));
                return responder.respond(Response::new(Vec::new()));
            }
            let (kind, body): (_, &'static [u8]) = match path {
                "/ui.css" => ("text/css", include_bytes!("../ui/ui.css")),
                "/downloads.js" => ("text/javascript", include_bytes!("../ui/downloads.js")),
                "/print.js" => ("text/javascript", include_bytes!("../ui/print.js")),
                "/update.js" => ("text/javascript", include_bytes!("../ui/update.js")),
                "/consent.js" => ("text/javascript", include_bytes!("../ui/consent.js")),
                "/pdf.js" => ("text/javascript", include_bytes!("../ui/pdf.js")),
                "/ui.js" => ("text/javascript", include_bytes!("../ui/ui.js")),
                "/logo.png" => ("image/png", include_bytes!("../ui/logo.png")),
                _ => ("text/html; charset=utf-8", include_bytes!("../ui/index.html")),
            };
            let answer = Response::builder()
                .header("Content-Type", kind)
                .header(
                    "Content-Security-Policy",
                    "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: http: data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
                )
                .body(body);
            if let Ok(answer) = answer {
                responder.respond(answer);
            }
        })
        .with_url("ingun://ui/")
        .with_navigation_handler(|url| url.starts_with("ingun://ui/") || url.starts_with("http://ingun.ui/"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_ipc_handler(move |request| {
            let _ = proxy.send_event(Msg::Ui(id, request.into_body()));
        })
        // Linux registers a custom protocol once per context, so each interface gets its own there.
        .with_incognito(host.private || cfg!(target_os = "linux"))
        .with_background_color(if host.dark.get() { (27, 20, 41, 255) } else { (246, 243, 251, 255) })
        .with_devtools(cfg!(debug_assertions))
        .with_bounds(rect(0.0, 0.0, w, h));
    let view = host.build(platform::configure(builder, host, true))?;
    platform::hook(&view, Source::Ui(id), &host.proxy);
    Ok(view)
}

/// How to load a page again.
#[derive(Clone, Copy)]
pub enum Again {
    /// Ask the site whether the copy that the engine kept is still right.
    Check,
    /// Do not use that copy.
    Anew,
}

pub fn build_tab(host: &Rc<Host>, id: TabId, url: &str, again: Option<Again>) -> wry::Result<WebView> {
    let mut context = host.context.borrow_mut();
    let builder = WebViewBuilder::new_with_web_context(&mut context).with_visible(false);
    if !cfg!(windows) {
        return finish_tab(host, id, platform::configure(builder.with_url(url), host, false));
    }
    // The hooks have to be there before the first page, which may be a PDF.
    let view = finish_tab(host, id, platform::configure(builder, host, false))?;
    // To the engine this is a first visit, for which it would take its own copy as long as the site allows.
    match again {
        Some(again) => {
            let wish = HeaderValue::from_static(if matches!(again, Again::Anew) { "no-cache" } else { "max-age=0" });
            view.load_url_with_headers(url, HeaderMap::from_iter([(CACHE_CONTROL, wish)]))?;
        }
        None => view.load_url(url)?,
    }
    Ok(view)
}

fn finish_tab(host: &Rc<Host>, id: TabId, builder: WebViewBuilder) -> wry::Result<WebView> {
    let send = |msg: fn(TabId, String) -> Msg| {
        let proxy = host.proxy.clone();
        move |text: String| {
            let _ = proxy.send_event(msg(id, text));
        }
    };
    let load = host.proxy.clone();
    let heading = host.proxy.clone();
    let start = host.proxy.clone();
    let end = host.proxy.clone();
    let page = host.proxy.clone();
    let opener = Rc::downgrade(host);
    let downloads = Rc::downgrade(host);
    let builder = match platform::user_agent() {
        Some(agent) => builder.with_user_agent(agent),
        None => builder,
    };
    #[cfg(feature = "testing")]
    let builder = builder.with_initialization_script_for_main_only(ERROR_SCRIPT, true);
    #[cfg(windows)]
    let builder = builder.with_initialization_script_for_main_only(platform::PRINT_SCRIPT, false);
    // Linux has its own way in `platform`.
    let builder = if cfg!(target_os = "linux") {
        builder
    } else {
        builder
            .with_download_started_handler(move |url, path| {
                let Some(host) = downloads.upgrade() else { return false };
                let name = download_name(path, &url);
                // Without its final place yet when the user is asked for it.
                *path = if running::asking() { host.download_dir.borrow().join(name) } else { free_path(&host.download_dir.borrow(), &name) };
                let download = new_download_id();
                let _ = start.send_event(Msg::DownloadStart { tab: id, id: download, url, path: path.clone() });
                true
            })
            .with_download_completed_handler(move |url, path, ok| {
                let _ = end.send_event(Msg::DownloadEnd { url, path, ok });
            })
    };
    let builder = builder
        .with_initialization_script_for_main_only(PAGE_SCRIPT, true)
        .with_initialization_script_for_main_only(LOGIN_SCRIPT, true)
        .with_initialization_script_for_main_only(ads_script(&host.blocking.borrow()), true)
        .with_initialization_script_for_main_only(MEDIA_SCRIPT, false)
        .with_ipc_handler(move |request| {
            let url = request.uri().to_string();
            let _ = page.send_event(Msg::Page(id, url, request.into_body()));
        })
        .with_devtools(true)
        .with_back_forward_navigation_gestures(true)
        .with_hotkeys_zoom(true)
        .with_incognito(host.private)
        .with_bounds(host.area.get())
        .with_document_title_changed_handler(send(Msg::Title))
        .with_on_page_load_handler(move |event, url| {
            let _ = load.send_event(Msg::Load(id, matches!(event, PageLoadEvent::Started), url));
        })
        // Without a handler macOS would grant camera and microphone silently.
        .with_permission_handler(|_| PermissionResponse::Default)
        .with_navigation_handler(move |url| {
            if crime::stops_on_the_way(&url) {
                let _ = heading.send_event(Msg::Crime { id, url, popup: false });
                return false;
            }
            let _ = heading.send_event(Msg::Heading(id, url.clone()));
            let scheme = url.split(':').next().unwrap_or_default().to_ascii_lowercase();
            // WebView2 asks the user before it opens another app; the WebKit ports do not open them at all.
            if !cfg!(windows) && matches!(scheme.as_str(), "mailto" | "tel" | "sms" | "facetime" | "zoommtg" | "msteams" | "tg" | "line") {
                platform::open_external(&url);
                return false;
            }
            true
        })
        .with_new_window_req_handler(move |url, features| {
            let Some(host) = opener.upgrade() else { return NewWindowResponse::Deny };
            if !platform::popup_allowed() {
                return NewWindowResponse::Deny;
            }
            if crime::stops(&url) {
                let _ = host.proxy.send_event(Msg::Crime { id, url, popup: true });
                return NewWindowResponse::Deny;
            }
            let background = features.size.is_some_and(|s| (s.width, s.height) == BACKGROUND_SIZE);
            let new_id = new_tab_id();
            let built = {
                // Creating a view runs the message loop on Windows, so another view may be half made.
                let Ok(mut context) = host.context.try_borrow_mut() else { return NewWindowResponse::Deny };
                let builder = WebViewBuilder::new_with_web_context(&mut context).with_visible(false);
                finish_tab(&host, new_id, platform::configure_popup(platform::configure(builder, &host, false), &features.opener))
            };
            let Ok(view) = built else { return NewWindowResponse::Deny };
            let response = platform::popup_response(&view);
            ADOPTABLE.with_borrow_mut(|v| v.push((new_id, view)));
            let _ = host.proxy.send_event(Msg::Adopt { opener: id, id: new_id, url, background });
            response
        });
    let view = host.build(builder)?;
    platform::hook(&view, Source::Tab(id), &host.proxy);
    platform::tune_tab(&view, host);
    Ok(view)
}

pub fn download_name(suggested: &std::path::Path, url: &str) -> String {
    let from_url = || {
        url::Url::parse(url).ok()?.path_segments()?.next_back().filter(|s| !s.is_empty()).map(str::to_owned)
    };
    let name = suggested.file_name().map(|n| n.to_string_lossy().into_owned()).or_else(from_url).unwrap_or_default();
    // The engine numbers names that are taken in its own folder, which says nothing about the folder used here.
    let plain = from_url().map(|n| safe_name(&decode(&n))).filter(|n| is_numbered(&name, n));
    plain.unwrap_or_else(|| safe_name(&name))
}

pub fn decode(text: &str) -> String {
    let kept = text.replace('+', "%2B").replace('&', "%26").replace('=', "%3D");
    url::form_urlencoded::parse(kept.as_bytes()).next().map(|(name, _)| name.into_owned()).unwrap_or_default()
}

/// Whether a name is the plain one with a number, such as "a (1).txt" for "a.txt".
fn is_numbered(name: &str, plain: &str) -> bool {
    name.match_indices(" (").any(|(start, _)| {
        let rest = &name[start + 2..];
        let Some((number, end)) = rest.split_once(')') else { return false };
        !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) && format!("{}{end}", &name[..start]) == plain
    })
}

pub fn safe_name(name: &str) -> String {
    let name: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let name = name.trim_matches(['.', ' ']);
    if name.is_empty() { "download".into() } else { name.into() }
}

pub fn free_path(dir: &std::path::Path, name: &str) -> PathBuf {
    let _ = std::fs::create_dir_all(dir);
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, format!(".{ext}")),
        _ => (name, String::new()),
    };
    (0..)
        .map(|n| dir.join(if n == 0 { name.to_owned() } else { format!("{stem} ({n}){ext}") }))
        .find(|p| !p.exists() && !running::is_avoided(p))
        .unwrap()
}

pub fn download_dir(settings: &store::Settings) -> PathBuf {
    if settings.download_dir.is_empty() {
        dirs::download_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir)
    } else {
        PathBuf::from(&settings.download_dir)
    }
}

/// Finds the page's icon. The result is JSON text.
pub const ICON_SCRIPT: &str = r#"(()=>{const l=[...document.querySelectorAll('link[rel~="icon"],link[rel="apple-touch-icon"]')]
.filter(x=>/^https?:/.test(x.href)).sort((a,b)=>s(a)-s(b));function s(x){const n=parseInt(x.sizes&&x.sizes.value)||24;
return Math.abs(n-32)+(x.rel.includes('apple')?500:0)}
return l.length?l[0].href:/^https?:/.test(location.href)?location.origin+'/favicon.ico':''})()"#;

/// Tells whether a tab can sleep without losing anything, and where it was scrolled to.
pub const PROBE_SCRIPT: &str = r"(()=>({dirty:!!window.__ingun&&__ingun.typed(),
playing:[...document.querySelectorAll('video,audio')].some(m=>!m.paused&&!m.ended&&!m.muted)||!!document.pictureInPictureElement,
x:Math.round(scrollX),y:Math.round(scrollY)}))()";

/// Finds what a page asks for. The result is JSON text.
pub const PAGE_SCAN: &str = include_str!("../../shared/page.js");

/// 1 when the page used the last shortcut, 0 when it did not and 2 when it has not seen it yet.
pub const KEY_SCRIPT: &str = "window.__ingun?__ingun.key():0";

/// A `Cookie` header. Values that would not fit in one are left out.
pub fn cookie_line(pairs: impl Iterator<Item = (String, String)>) -> String {
    let plain = |s: &str| !s.contains([';', '\r', '\n']);
    pairs.filter(|(n, v)| plain(n) && plain(v)).map(|(n, v)| if n.is_empty() { v } else { format!("{n}={v}") }).collect::<Vec<_>>().join("; ")
}

/// Whether the engine would send a cookie to an address. A domain with a dot in front includes the hosts below it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn cookie_fits(domain: &str, path: &str, secure: bool, target: &url::Url) -> bool {
    let (host, domain) = (target.host_str().unwrap_or_default(), domain.to_lowercase());
    let host_fits = match domain.strip_prefix('.') {
        Some(bare) => host == bare || host.ends_with(&domain),
        None => host == domain,
    };
    let path_fits = target.path().strip_prefix(path).is_some_and(|rest| path.ends_with('/') || rest.is_empty() || rest.starts_with('/'));
    host_fits && path_fits && (!secure || target.scheme() == "https")
}

/// Whether an answer is a list of the parts of a video, by its type or its address.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_playlist(url: &str, kind: &str) -> bool {
    let kind = kind.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    let path = url.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    matches!(kind.as_str(), "application/vnd.apple.mpegurl" | "application/x-mpegurl" | "audio/mpegurl" | "audio/x-mpegurl" | "application/dash+xml")
        || path.ends_with(".m3u8")
        || path.ends_with(".mpd")
}

pub fn is_recordable(url: &str) -> bool {
    address::is_web(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_names_are_safe() {
        let name = |p: &str, u: &str| download_name(std::path::Path::new(p), u);
        assert_eq!(name("report.pdf", ""), "report.pdf");
        assert_eq!(name("", "https://a.example/x/file.zip?token=1"), "file.zip");
        assert_eq!(name("", "https://a.example/"), "download");
        assert_eq!(name("a*b?.txt", ""), "a_b_.txt");
        assert_eq!(name("", "https://a.example/%2e%2e"), "download");
        assert_eq!(name("รูปแมว.png", ""), "รูปแมว.png");
        assert_eq!(name("file (1).bin", "https://a.example/file.bin?x"), "file.bin");
        assert_eq!(name("แมว+a (12).tar.gz", "https://a.example/%E0%B9%81%E0%B8%A1%E0%B8%A7+a.tar.gz"), "แมว+a.tar.gz");
        assert_eq!(name("file (1).bin", "https://a.example/file%20(1).bin"), "file (1).bin");
        assert_eq!(name("report (2024).pdf", "https://a.example/get"), "report (2024).pdf");
    }

    #[test]
    fn cookies_go_only_where_the_engine_sends_them() {
        let fits = |domain, path, secure, url| cookie_fits(domain, path, secure, &url::Url::parse(url).unwrap());
        assert!(fits(".a.example", "/", true, "https://cdn.a.example/x"));
        assert!(fits(".a.example", "/", false, "http://a.example/x"));
        assert!(fits("a.example", "/x", false, "https://a.example/x/y"));
        assert!(!fits("a.example", "/", false, "https://cdn.a.example/x"));
        assert!(!fits(".a.example", "/", false, "https://bada.example/x"));
        assert!(!fits("a.example", "/", true, "http://a.example/x"));
        assert!(!fits("a.example", "/x", false, "https://a.example/xy"));
        let pairs = [("a", "1"), ("b", "2;3"), ("c", "4")].map(|(n, v)| (n.to_owned(), v.to_owned()));
        assert_eq!(cookie_line(pairs.into_iter()), "a=1; c=4");
    }

    #[test]
    fn playlists() {
        assert!(is_playlist("https://a.example/get?id=1", "application/vnd.apple.mpegURL; charset=utf-8"));
        assert!(is_playlist("https://a.example/live/Index.M3U8?t=1", ""));
        assert!(!is_playlist("https://a.example/a.mp4", "video/mp4"));
        assert!(!is_playlist("https://a.example/a?b=.mpd", "text/html"));
    }

    #[test]
    fn existing_downloads_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("ingun-free-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.tar.gz"), "").unwrap();
        assert_eq!(free_path(&dir, "a.tar.gz"), dir.join("a.tar (1).gz"));
        assert_eq!(free_path(&dir, "b.txt"), dir.join("b.txt"));
    }
}
