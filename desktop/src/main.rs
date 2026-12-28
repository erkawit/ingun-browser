//! IngUn Browser for Windows, macOS and Linux.
//!
//! The interface is one small web view that fills the window. Each awake tab is another web view
//! placed on top of it, below the toolbar. Built-in pages such as the start page and settings are
//! drawn by the interface itself, so they need no extra web view.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod addons;
mod address;
mod antivirus;
mod app;
mod block;
mod capture;
mod crime;
mod handoff;
mod import;
mod keys;
mod lookalike;
mod menu;
mod pdf;
mod platform;
mod running;
mod single;
mod store;
mod update;
mod vault;
mod view;

use serde_json::Value;
use std::path::PathBuf;
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
};

pub type TabId = u32;
pub type WinId = u32;
pub type Proxy = EventLoopProxy<Msg>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Ui(WinId),
    Tab(TabId),
}

/// Everything the web views, menus and other processes report to the app.
#[derive(Debug)]
pub enum Msg {
    /// A request from the interface.
    Ui(WinId, String),
    /// A shortcut pressed while a web view had the focus.
    Key(Source, Value),
    /// A shortcut the page may want first. The number counts how often the page was asked.
    SoftKey(Source, Value, u8),
    KeyAnswer(TabId, Value, u8, String),
    Menu(String),
    Title(TabId, String),
    Url(TabId, String),
    Load(TabId, bool, String),
    /// The engine is about to load an address, which may still become a download.
    Heading(TabId, String),
    Icon(TabId, String),
    Audio(TabId),
    Fullscreen(TabId, bool),
    Adopt { opener: TabId, id: TabId, url: String, background: bool },
    CloseTab(TabId),
    Crashed(TabId),
    /// What a page says about itself, see `shared/page.js`.
    Scanned(TabId, String),
    /// The way to a site known for crime was stopped. A new tab was meant for it if `popup` says so.
    Crime { id: TabId, url: String, popup: bool },
    /// Whether that address belonged to a frame inside the page.
    CrimeFrame(TabId, String, bool),
    #[cfg(target_os = "macos")]
    LoadFailed(TabId),
    Probe(TabId, String),
    DownloadStart { tab: TabId, id: u64, url: String, path: PathBuf },
    DownloadEnd { url: String, path: Option<PathBuf>, ok: bool },
    /// A file the user wanted to keep is in its place, or could not be put there.
    Kept(u64, bool),
    /// What IngUn Antivirus said about a download.
    Checked(u64, String),
    /// The cookies for a job that goes to IngUn Downloader, and what became of the job.
    JobCookies(u64, String),
    JobDone(u64, handoff::Outcome),
    /// A video that the engine noticed: its address and that of the page or frame it is for.
    #[cfg_attr(not(windows), allow(dead_code))]
    Media(TabId, String, String),
    FilterReady,
    /// The slow part of a request to the account is done.
    Account(WinId, app::account::Answer),
    /// What the script in a page noticed, with the page's address.
    Page(TabId, String, String),
    Update(app::update::News),
    Offer(TabId),
    OfferAnswer(TabId, bool),
    ForgetCopied,
    /// What the PDF process answered, and to which question.
    Pdf(TabId, &'static str, Value),
    /// A file dropped on the pages of a PDF, and the place for it. None if it was not a PDF.
    PdfDropped(TabId, Option<PathBuf>, usize),
    PdfSaved { tab: TabId, path: PathBuf, whole: bool, then: Value, error: Option<String> },
    /// The engine made a page into a PDF for the print page.
    Sheets(TabId, PathBuf, bool),
    /// The user pressed print in the engine's own PDF viewer: its session, and that of the frame in it.
    #[cfg(windows)]
    PrintViewer(TabId, String, String),
    /// A script asked to print the PDF in the frame with this address.
    #[cfg(windows)]
    PrintFrame(TabId, String),
    /// What that viewer or frame shows, if it is a file inside a page.
    #[cfg(windows)]
    PrintFile(TabId, PathBuf),
    /// What a printer said, or how printing went.
    Print(WinId, &'static str, Value),
    /// A command that waited for an answer about unsaved changes.
    Again(WinId, Value),
    /// The page was scrolled through and is ready for its picture.
    Capture { tab: TabId, full: bool, path: PathBuf },
    Captured { win: WinId, id: u64, error: Option<String> },
    Open(Vec<String>),
    #[cfg(feature = "testing")]
    Test(String),
}

pub fn data_dir() -> PathBuf {
    // INGUN_PROFILE gives a separate profile, for example for testing.
    std::env::var_os("INGUN_PROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("IngUn Browser"))
}

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().is_some_and(|a| a == pdf::WORKER) {
        return pdf::work(std::path::Path::new(&arguments.next().unwrap_or_default()));
    }
    #[cfg(target_os = "linux")]
    platform::protect();
    update::wait_for_old();
    let dir = data_dir();
    let urls: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).map(|a| from_argument(&a)).collect();
    let private = std::env::args().any(|a| a == "--private");

    let event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let remote = proxy.clone();
    if !single::claim(&dir, &urls, move |urls| {
        let _ = remote.send_event(Msg::Open(urls));
    }) {
        return;
    }
    if let Err(e) = wry::webview_version() {
        platform::missing_engine(&e.to_string());
        return;
    }
    let menu_proxy = proxy.clone();
    muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: muda::MenuEvent| {
        let _ = menu_proxy.send_event(Msg::Menu(e.id.0));
    })));
    #[cfg(feature = "testing")]
    read_test_commands(proxy.clone());

    let mut app = app::App::new(dir, proxy);
    event_loop.run(move |event, target, flow| {
        match event {
            Event::NewEvents(StartCause::Init) => app.start(target, urls.clone(), private),
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => app.wake_up(),
            Event::UserEvent(msg) => app.handle(target, msg),
            Event::Opened { urls } => app.handle(target, Msg::Open(urls.into_iter().map(String::from).collect())),
            Event::WindowEvent { window_id, event, .. } => match event {
                WindowEvent::CloseRequested => app.close_window(target, window_id),
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => app.resized(window_id),
                WindowEvent::Focused(true) => app.focused(window_id),
                WindowEvent::ThemeChanged(_) => app.apply_theme(),
                _ => {}
            },
            Event::MainEventsCleared => app.sync(),
            Event::LoopDestroyed => app.shutdown(),
            _ => {}
        }
        *flow = if app.finished() { ControlFlow::Exit } else { ControlFlow::WaitUntil(app.next_tick()) };
    });
}

/// A command line argument is a file when one exists at that path, otherwise a URL or search.
fn from_argument(arg: &str) -> String {
    match std::path::absolute(arg) {
        Ok(path) if path.is_file() => url::Url::from_file_path(path).map(String::from).unwrap_or_else(|()| arg.into()),
        _ => arg.to_owned(),
    }
}

#[cfg(feature = "testing")]
fn read_test_commands(proxy: Proxy) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            let _ = proxy.send_event(Msg::Test(line));
        }
    });
}
