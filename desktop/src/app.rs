//! Windows, tabs and the commands that act on them.

pub mod account;
mod consent;
mod document;
mod downloader;
mod downloads;
mod picture;
pub mod print;
pub mod update;

use account::Account;
use crate::{
    Msg, Proxy, Source, TabId, WinId, addons, address, antivirus,
    crime::{self, Why},
    import, menu, pdf, platform, running,
    store::{Bookmark, File, SavedTab, SavedWindow, Store, now},
    view::{self, Again, Host},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};
use tao::{
    dpi::LogicalSize,
    event_loop::EventLoopWindowTarget,
    window::{Fullscreen, Icon, Theme, WindowBuilder, WindowId},
};
use wry::{WebContext, WebView};

pub const HOME: &str = "ingun:home";
const ZOOM_STEPS: &[f64] = &[0.3, 0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.2, 1.33, 1.5, 1.7, 2.0, 2.4, 3.0, 4.0, 5.0];
const TRAIL_LIMIT: usize = 30;
/// Some pages, such as news sites with live updates, never finish loading.
const STUCK: Duration = Duration::from_secs(45);
/// How long a pinned tab keeps working out of sight.
const FREEZE: Duration = Duration::from_secs(60);

type Target = EventLoopWindowTarget<Msg>;

struct Tab {
    id: TabId,
    /// The tab with the page that opened this one.
    opener: Option<TabId>,
    url: String,
    title: String,
    icon: String,
    /// None while the tab sleeps or shows a built-in page.
    view: Option<WebView>,
    loading: bool,
    pinned: bool,
    /// The user put the tab to sleep, so it is not loaded ahead of time.
    rested: bool,
    /// The tab loads ahead of time: neither a visit nor a reason to show an error.
    quiet: bool,
    /// The page is paused but still in memory.
    frozen: bool,
    muted: bool,
    playing: bool,
    /// "crash", "error" or "crime" when the interface shows a message in place of the page.
    problem: &'static str,
    /// What is wrong with the site, when the problem is "crime".
    why: Value,
    /// An address known for crime that was stopped, until it is clear whether the page itself was going there.
    stopped: String,
    /// The PDF file the interface shows for this tab.
    pdf: Option<document::Shown>,
    /// The print page covers this tab.
    print: Option<print::Sheets>,
    /// The address the engine started to load last.
    started: String,
    used: Instant,
    /// Addresses visited in the current view, ending with the current one.
    trail: Vec<String>,
    /// Addresses from before the current view was made. Engines cannot restore these themselves.
    earlier: Vec<String>,
    /// The page has a password field.
    has_login: bool,
    /// The name typed in the first step of a login that asks for the password on the next page.
    login_user: String,
    /// Videos and music that the page plays, for IngUn Downloader.
    media: Vec<downloader::Media>,
    /// The page plays protected videos, which cannot be saved.
    protected: bool,
    /// Scroll position to return to after waking.
    scroll: Option<(f64, f64)>,
    /// The user asked to load a tab without a view again: how its next view treats copies that the engine kept.
    again: Option<Again>,
}

impl Tab {
    fn new(id: TabId, url: &str) -> Self {
        Self {
            id,
            opener: None,
            url: url.into(),
            title: String::new(),
            icon: String::new(),
            view: None,
            loading: false,
            pinned: false,
            rested: false,
            quiet: false,
            frozen: false,
            muted: false,
            playing: false,
            problem: "",
            why: Value::Null,
            stopped: String::new(),
            pdf: None,
            print: None,
            started: String::new(),
            used: Instant::now(),
            trail: Vec::new(),
            earlier: Vec::new(),
            has_login: false,
            login_user: String::new(),
            media: Vec::new(),
            protected: false,
            scroll: None,
            again: None,
        }
    }

    fn from_saved(saved: &SavedTab) -> Self {
        Self {
            title: saved.title.clone(),
            icon: saved.icon.clone(),
            pinned: saved.pinned,
            ..Self::new(view::new_tab_id(), &saved.url)
        }
    }

    fn saved(&self) -> SavedTab {
        SavedTab { url: self.url.clone(), title: self.title.clone(), icon: self.icon.clone(), pinned: self.pinned }
    }

    fn drop_view(&mut self) -> Option<WebView> {
        self.loading = false;
        self.playing = false;
        self.frozen = false;
        self.media.clear();
        self.protected = false;
        self.trail.pop();
        self.earlier.append(&mut self.trail);
        let excess = self.earlier.len().saturating_sub(TRAIL_LIMIT);
        self.earlier.drain(..excess);
        #[cfg(target_os = "macos")]
        platform::forget(self.id);
        self.view.take()
    }

    /// Keeps `trail` in step with the engine: a move to the previous address is a step back.
    fn moved(&mut self, url: &str) {
        self.url = url.into();
        let len = self.trail.len();
        if self.trail.last().is_some_and(|u| u == url) {
        } else if len >= 2 && self.trail[len - 2] == url {
            self.trail.pop();
        } else {
            self.trail.push(url.into());
        }
    }

    fn can_go_back(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.can_go_back().unwrap_or(false)) || !self.earlier.is_empty()
    }

    fn can_go_forward(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.can_go_forward().unwrap_or(false))
    }

    fn run(&self, script: &str) {
        if let Some(view) = &self.view {
            let _ = view.evaluate_script(script);
        }
    }
}

struct Win {
    // Views are declared first so that they are dropped before the window they are in.
    ui: WebView,
    tabs: Vec<Tab>,
    active: TabId,
    ready: bool,
    /// Heights the interface asked for: the toolbars, and open suggestions that push the page down.
    top: f64,
    shift: f64,
    /// The page itself is full screen, as with a video.
    page_fullscreen: bool,
    /// The menu under the download button is open.
    shelf: bool,
    /// A menu of the interface shows over the page.
    room: bool,
    /// A download began, which the interface has yet to show.
    started: bool,
    /// How the last download ended, until the user looks: "done", "failed" or empty.
    news: &'static str,
    closed: Vec<(usize, SavedTab)>,
    query: String,
    last_state: String,
    host: Rc<Host>,
}

impl Win {
    fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    fn index(&self, id: TabId) -> usize {
        self.tabs.iter().position(|t| t.id == id).unwrap_or(0)
    }

    fn send(&self, message: &Value) {
        if self.ready {
            let _ = self.ui.evaluate_script(&format!("receive({message})"));
        }
    }

    fn saved(&self) -> SavedWindow {
        SavedWindow { tabs: self.tabs.iter().map(Tab::saved).collect(), active: self.index(self.active) }
    }

    /// Lets a menu of the interface show over the page: its place in the window, or null when it closed.
    fn make_room(&mut self, place: &Value, focus: bool) {
        let place: Option<[f64; 4]> = serde_json::from_value(place.clone()).ok();
        self.room = place.is_some();
        let area = self.host.area.get().position.to_logical::<f64>(1.0);
        let hole = place.map(|[x, y, w, h]| [x - area.x, y - area.y, w, h]);
        platform::uncover(&self.ui, self.tab(self.active).and_then(|t| t.view.as_ref()), hole, self.host.window.scale_factor(), focus);
    }

    fn layout(&self) {
        let (w, h) = self.host.size();
        let _ = self.ui.set_bounds(view::rect(0.0, 0.0, w, h));
        let (top, shift) = if self.page_fullscreen { (0.0, 0.0) } else { (self.top, self.shift) };
        // The page moves down without changing size, so it does not have to be laid out again.
        let height = h - top - if cfg!(target_os = "linux") { shift } else { 0.0 };
        self.host.area.set(view::rect(0.0, top + shift, w, height));
        if let Some(view) = self.tab(self.active).and_then(|t| t.view.as_ref()) {
            let _ = view.set_bounds(self.host.area.get());
        }
    }
}

pub struct App {
    wins: Vec<Win>,
    /// Views of closed tabs that still have a download running.
    parked: Vec<(TabId, WebView)>,
    /// Running downloads and the tab each one came from.
    active_downloads: HashMap<u64, TabId>,
    /// Tabs with a running download that the engine closed.
    orphans: HashSet<TabId>,
    /// What the files of running downloads look like, and since when.
    looks: HashMap<u64, (running::Look, Instant)>,
    /// Downloads that wait for the user to say whether to keep the file.
    held: HashSet<u64>,
    /// Downloads whose file is being checked or moved at this moment.
    trying: HashSet<u64>,
    downloader: downloader::Downloader,
    /// Jobs that IngUn Downloader has yet to answer, by the number of the download.
    handing: HashMap<u64, downloader::Handing>,
    /// Bytes so far and in all of each running download, as last sent to the interface.
    progress: HashMap<u64, (u64, u64)>,
    last_step: Instant,
    /// Addresses of downloads the user stopped, whose end the engine may still report.
    stopped: Vec<(String, Instant)>,
    store: Store,
    account: Account,
    context: Rc<RefCell<WebContext>>,
    proxy: Proxy,
    /// PDF files on their way from the web: where they go, their address and the tab.
    pdfs: HashMap<PathBuf, (String, TabId)>,
    /// The tab to reload once the changed block list is in force.
    reload_when_filtered: Option<(WinId, TabId)>,
    focused: WinId,
    next_win: WinId,
    system_thai: bool,
    changed: bool,
    session_changed: bool,
    last_tick: Instant,
    last_sweep: Instant,
    done: bool,
    updates: update::Updates,
    /// The update that waits to be installed was shown since the start.
    asked: bool,
    /// What the tests answer when the app asks where files go.
    #[cfg(feature = "testing")]
    picks: Vec<Option<PathBuf>>,
    #[cfg(target_os = "macos")]
    menu_bar: Option<muda::Menu>,
}

impl App {
    pub fn new(dir: PathBuf, proxy: Proxy) -> Self {
        let _ = std::fs::remove_dir_all(pdf::cache());
        Self {
            wins: Vec::new(),
            parked: Vec::new(),
            active_downloads: HashMap::new(),
            orphans: HashSet::new(),
            looks: HashMap::new(),
            held: HashSet::new(),
            trying: HashSet::new(),
            downloader: downloader::Downloader::new(&dir),
            handing: HashMap::new(),
            progress: HashMap::new(),
            last_step: Instant::now(),
            stopped: Vec::new(),
            context: Rc::new(RefCell::new(WebContext::new(Some(dir.join("engine"))))),
            account: Account::load(dir.join("account.ingun")),
            updates: update::Updates::new(dir.join("update")),
            asked: false,
            store: Store::open(dir),
            proxy,
            pdfs: HashMap::new(),
            reload_when_filtered: None,
            focused: 0,
            next_win: 1,
            system_thai: false,
            changed: true,
            session_changed: false,
            last_tick: Instant::now(),
            last_sweep: Instant::now(),
            done: false,
            #[cfg(feature = "testing")]
            picks: Vec::new(),
            #[cfg(target_os = "macos")]
            menu_bar: None,
        }
    }

    pub fn finished(&self) -> bool {
        self.done
    }

    // ---- Windows ----

    pub fn start(&mut self, target: &Target, urls: Vec<String>, private: bool) {
        platform::prepare_filter(&self.store.settings, &self.proxy);
        running::ask(self.holds_downloads());
        self.find_downloader();
        self.protect();
        self.rebuild_menu_bar();
        let session = std::mem::take(&mut self.store.session);
        if private {
            self.open_window(target, true, SavedWindow::default());
        } else {
            let restored = if self.store.settings.restore { session } else { Vec::new() };
            let mut windows: Vec<_> = restored.into_iter().filter(|w| !w.tabs.is_empty()).collect();
            if windows.is_empty() {
                windows.push(SavedWindow { tabs: vec![self.home_tab()], active: 0 });
            }
            // What the app was started with is in front from the beginning. Otherwise the page from last time
            // would load and show first.
            if let Some(last) = windows.last_mut() {
                last.show(urls.iter().map(|url| address::resolve(url, &self.store.settings.engine)));
            }
            for window in windows {
                self.open_window(target, false, window);
            }
        }
        self.open_urls(if private { &urls } else { &[] });
        if self.wins.is_empty() {
            self.done = true;
        }
    }

    fn home(&self) -> String {
        let home = &self.store.settings.homepage;
        if home.is_empty() { HOME.into() } else { address::resolve(home, &self.store.settings.engine) }
    }

    fn home_tab(&self) -> SavedTab {
        SavedTab { url: self.home(), ..SavedTab::default() }
    }

    fn open_window(&mut self, target: &Target, private: bool, saved: SavedWindow) {
        let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(), 64, 64).ok();
        // On a small screen the lower edge must not end up behind the taskbar.
        let screen = target.primary_monitor().map(|m| m.size().to_logical::<f64>(m.scale_factor()));
        let (w, h) = screen.map_or((1200.0, 800.0), |s| ((s.width - 40.0).min(1200.0), (s.height - 120.0).min(800.0)));
        let window = WindowBuilder::new()
            .with_title("IngUn Browser")
            .with_inner_size(LogicalSize::new(w.max(420.0), h.max(320.0)))
            .with_min_inner_size(LogicalSize::new(420.0, 320.0))
            .with_maximized(self.store.settings.maximized)
            .with_theme(self.theme())
            .with_window_icon(icon)
            .build(target);
        let window = match window {
            Ok(window) => window,
            Err(e) => return eprintln!("could not open a window: {e}"),
        };
        let id = self.next_win;
        self.next_win += 1;
        let dark = window.theme() == Theme::Dark;
        let host = Rc::new(Host {
            window,
            id,
            private,
            proxy: self.proxy.clone(),
            context: self.context.clone(),
            save_passwords: Cell::new(self.engine_saves_passwords()),
            keep_forms: Cell::new(self.store.settings.may_keep_secrets()),
            blocking: RefCell::new(self.blocking()),
            dark: Cell::new(dark),
            download_dir: RefCell::new(view::download_dir(&self.store.settings)),
            area: Cell::new(view::rect(0.0, 84.0, 1200.0, 716.0)),
            #[cfg(target_os = "linux")]
            fixed: gtk::Fixed::new(),
        });
        platform::prepare_window(&host);
        let ui = match view::build_ui(&host) {
            Ok(ui) => ui,
            Err(e) => {
                platform::missing_engine(&e.to_string());
                return;
            }
        };
        let mut tabs: Vec<Tab> = saved.tabs.iter().map(Tab::from_saved).collect();
        if tabs.is_empty() {
            tabs.push(Tab::new(view::new_tab_id(), HOME));
        }
        let active = tabs[saved.active.min(tabs.len() - 1)].id;
        self.wins.push(Win {
            ui,
            tabs,
            active,
            ready: false,
            top: 84.0,
            shift: 0.0,
            page_fullscreen: false,
            shelf: false,
            room: false,
            started: false,
            news: "",
            closed: Vec::new(),
            query: String::new(),
            last_state: String::new(),
            host,
        });
        self.focused = id;
        self.select(id, active);
    }

    fn win(&self, id: WinId) -> Option<&Win> {
        self.wins.iter().find(|w| w.host.id == id)
    }

    fn win_mut(&mut self, id: WinId) -> Option<&mut Win> {
        self.wins.iter_mut().find(|w| w.host.id == id)
    }

    fn by_window(&self, id: WindowId) -> Option<WinId> {
        self.wins.iter().find(|w| w.host.window.id() == id).map(|w| w.host.id)
    }

    fn owner(&self, tab: TabId) -> Option<WinId> {
        self.wins.iter().find(|w| w.tab(tab).is_some()).map(|w| w.host.id)
    }

    fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.wins.iter_mut().find_map(|w| w.tab_mut(id))
    }

    pub fn focused(&mut self, id: WindowId) {
        if let Some(id) = self.by_window(id) {
            self.focused = id;
            self.find_downloader();
            self.look_for_wish();
        }
    }

    pub fn resized(&mut self, id: WindowId) {
        if let Some(win) = self.by_window(id).and_then(|id| self.win(id)) {
            win.layout();
        }
    }

    pub fn close_window(&mut self, target: &Target, id: WindowId) {
        if let Some(id) = self.by_window(id) {
            self.command(target, id, &json!({"c": "closeWindow"}));
        }
    }

    fn remove_window(&mut self, id: WinId) {
        let normal = self.wins.iter().filter(|w| !w.host.private).count();
        if self.win(id).is_some_and(|w| !w.host.private) && normal == 1 {
            // The last window is what the next start restores.
            self.save_session();
        }
        if let Some(w) = self.wins.iter().find(|w| w.host.id == id) {
            // The engine has to hear about downloads that wait while it is still there.
            let gone: Vec<u64> = self.active_downloads.iter().filter(|(d, t)| self.handing.contains_key(d) && (self.wins.len() == 1 || w.tab(**t).is_some())).map(|(d, _)| *d).collect();
            for download in gone {
                self.finish(download, "failed");
            }
        }
        self.wins.retain(|w| w.host.id != id);
        if self.wins.is_empty() {
            self.done = true;
        } else {
            self.focused = self.wins[self.wins.len() - 1].host.id;
            if self.wins.iter().any(|w| !w.host.private) {
                self.session_changed = true;
            }
        }
    }

    /// Remembers whether the user keeps the window maximized, for the next one that opens.
    fn note_size(&mut self) {
        let mut normal = self.wins.iter().filter(|w| !w.host.private);
        let Some(win) = normal.clone().find(|w| w.host.id == self.focused).or_else(|| normal.next()) else { return };
        let window = &win.host.window;
        // A full screen or minimized window does not tell what it goes back to.
        if window.fullscreen().is_some() || window.is_minimized() {
            return;
        }
        let maximized = window.is_maximized();
        if maximized != self.store.settings.maximized {
            self.store.settings.maximized = maximized;
            self.store.touch(File::Settings);
        }
    }

    fn save_session(&mut self) {
        self.note_size();
        self.store.session = self.wins.iter().filter(|w| !w.host.private).map(Win::saved).collect();
        self.store.touch(File::Session);
        self.session_changed = false;
    }

    fn quit(&mut self) {
        if self.wins.iter().any(|w| !w.host.private) {
            self.save_session();
        }
        self.handing.clear();
        self.wins.clear();
        self.done = true;
    }

    pub fn shutdown(&mut self) {
        if self.wins.iter().any(|w| !w.host.private) {
            self.save_session();
        }
        self.store.flush();
        self.forget_copied();
        self.backup();
        self.handing.clear();
        self.wins.clear();
        self.updates.finish();
    }

    // ---- Appearance ----

    fn thai(&self) -> bool {
        match self.store.settings.lang.as_str() {
            "th" => true,
            "en" => false,
            _ => self.system_thai,
        }
    }

    fn theme(&self) -> Option<Theme> {
        match self.store.settings.theme.as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        }
    }

    pub fn apply_theme(&mut self) {
        for win in &self.wins {
            let dark = match self.theme() {
                Some(theme) => theme == Theme::Dark,
                None => win.host.window.theme() == Theme::Dark,
            };
            win.host.dark.set(dark);
            platform::set_theme(&win.ui, dark);
            for view in win.tabs.iter().filter_map(|t| t.view.as_ref()) {
                platform::set_theme(view, dark);
            }
        }
        self.changed = true;
    }

    #[cfg(target_os = "macos")]
    fn rebuild_menu_bar(&mut self) {
        match menu::menu_bar(self.thai()) {
            Ok(bar) => {
                bar.init_for_nsapp();
                self.menu_bar = Some(bar);
            }
            Err(e) => eprintln!("menu bar unavailable: {e}"),
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn rebuild_menu_bar(&mut self) {}

    // ---- Tabs ----

    /// Shows a tab, waking it if it sleeps.
    fn select(&mut self, win: WinId, id: TabId) {
        let blocking = self.win(win).is_some_and(|w| self.is_covered(w.host.private));
        let Some(w) = self.win_mut(win) else { return };
        if w.tab(id).is_none() {
            return;
        }
        let previous = w.active;
        if previous != id || blocking {
            w.shelf = false;
            if w.room {
                w.make_room(&Value::Null, false);
            }
        }
        w.active = id;
        w.layout();
        if let Some(tab) = w.tab_mut(id) {
            (tab.rested, tab.quiet, tab.frozen) = (false, false, false);
        }
        if previous != id
            && let Some(old) = w.tab_mut(previous)
        {
            old.used = Instant::now();
            if let Some(view) = &old.view {
                let _ = view.set_visible(false);
                platform::set_background(view, true);
            }
        }
        self.wake(win, id);
        let Some(w) = self.win_mut(win) else { return };
        let covered = blocking || w.tab(id).is_some_and(|t| t.print.is_some());
        if let Some(view) = w.tab(id).and_then(|t| t.view.as_ref()) {
            platform::set_background(view, false);
            let _ = view.set_bounds(w.host.area.get());
            if covered {
                let _ = view.set_visible(false);
                let _ = w.ui.focus();
            } else {
                let _ = view.set_visible(true);
                let _ = view.focus();
            }
        } else {
            let _ = w.ui.focus();
        }
        self.changed = true;
        self.session_changed = true;
    }

    /// Makes the web view of a tab that has a web address but no view.
    fn wake(&mut self, win: WinId, id: TabId) {
        let zooms = self.store.settings.zoom.clone();
        let Some(w) = self.win_mut(win) else { return };
        let host = w.host.clone();
        let Some(tab) = w.tab_mut(id) else { return };
        tab.used = Instant::now();
        if tab.view.is_some() || tab.pdf.is_some() || address::is_internal(&tab.url) || !tab.problem.is_empty() {
            return;
        }
        let again = tab.again.take();
        if let Some(path) = pdf::local_file(&tab.url) {
            return tab.show_pdf(path);
        }
        match view::build_tab(&host, id, &tab.url, again) {
            Ok(view) => {
                platform::apply_filter(&view);
                if tab.muted {
                    platform::set_muted(&view, true);
                }
                if let Some(zoom) = address::host(&tab.url).and_then(|h| zooms.get(&h).copied()) {
                    let _ = view.zoom(zoom);
                }
                tab.loading = true;
                tab.trail = vec![tab.url.clone()];
                tab.view = Some(view);
            }
            Err(e) => {
                eprintln!("could not open a tab: {e}");
                tab.problem = "error";
            }
        }
    }

    fn sleep(&mut self, id: TabId, scroll: Option<(f64, f64)>) {
        if let Some(tab) = self.tab_mut(id)
            && tab.view.is_some()
        {
            tab.scroll = scroll;
            tab.drop_view();
            self.changed = true;
        }
    }

    fn add_tab(&mut self, win: WinId, url: &str, after: Option<TabId>, show: bool) -> Option<TabId> {
        let w = self.win_mut(win)?;
        let mut tab = Tab::new(view::new_tab_id(), url);
        tab.opener = after;
        let id = tab.id;
        let at = after.map_or(w.tabs.len(), |t| w.index(t) + 1);
        let pinned = w.tabs.iter().filter(|t| t.pinned).count();
        w.tabs.insert(at.max(pinned), tab);
        self.changed = true;
        self.session_changed = true;
        if show {
            self.select(win, id);
        }
        Some(id)
    }

    fn close_tab(&mut self, win: WinId, id: TabId) {
        let downloading = self.active_downloads.values().any(|t| *t == id);
        let Some(w) = self.win_mut(win) else { return };
        if w.tab(id).is_none() {
            return;
        }
        let index = w.index(id);
        let mut tab = w.tabs.remove(index);
        tab.leave_pdf();
        let saved = tab.saved();
        let view = tab.drop_view();
        if saved.url != HOME && !w.host.private {
            w.closed.push((index, saved));
            if w.closed.len() > 20 {
                w.closed.remove(0);
            }
        }
        let next = (w.active == id).then(|| w.tabs.get(index.min(w.tabs.len().saturating_sub(1))).map(|t| t.id));
        if let (true, Some(view)) = (downloading, view) {
            let _ = view.set_visible(false);
            self.parked.push((id, view));
        }
        self.changed = true;
        self.session_changed = true;
        match next {
            Some(Some(next)) => self.select(win, next),
            Some(None) => self.remove_window(win),
            None => {}
        }
    }

    /// Sends a tab to an address, replacing what it shows.
    fn go(&mut self, win: WinId, id: TabId, url: &str) {
        let zoom = address::host(url).and_then(|h| self.store.settings.zoom.get(&h).copied()).unwrap_or(1.0);
        let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(id)) else { return };
        tab.problem = "";
        tab.scroll = None;
        tab.again = None;
        tab.leave_pdf();
        match &tab.view {
            Some(view) if !address::is_internal(url) && pdf::local_file(url).is_none() => {
                tab.loading = true;
                let _ = view.zoom(zoom);
                let _ = view.load_url(url);
                let _ = view.focus();
            }
            _ => {
                if tab.url != url {
                    let current = tab.url.clone();
                    tab.drop_view();
                    tab.earlier.push(current);
                }
                tab.url = url.into();
                tab.title.clear();
                tab.icon.clear();
                self.show_again(win, id);
            }
        }
        self.changed = true;
        self.session_changed = true;
    }

    fn show_again(&mut self, win: WinId, id: TabId) {
        if self.win(win).is_some_and(|w| w.active == id) {
            self.select(win, id);
        }
    }

    fn back(&mut self, win: WinId, id: TabId) {
        let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(id)) else { return };
        tab.problem = "";
        if let Some(view) = tab.view.as_ref().filter(|v| v.can_go_back().unwrap_or(false)) {
            let _ = view.go_back();
        } else if let Some(url) = tab.earlier.pop() {
            tab.drop_view();
            tab.leave_pdf();
            tab.url = url;
            tab.title.clear();
            tab.icon.clear();
            self.show_again(win, id);
        }
        self.changed = true;
    }

    fn reload(&mut self, win: WinId, id: TabId, hard: bool) {
        let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(id)) else { return };
        tab.problem = "";
        match &tab.view {
            Some(view) if hard => platform::reload_all(view),
            Some(view) => drop(view.reload()),
            None => {
                tab.leave_pdf();
                tab.again = Some(if hard { Again::Anew } else { Again::Check });
                self.show_again(win, id);
            }
        }
        self.changed = true;
    }

    fn zoom(&mut self, win: WinId, step: i32) {
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(w.active) else { return };
        if tab.pdf.is_some() {
            return w.send(&json!({"type": "pdfZoom", "step": step}));
        }
        let (Some(view), Some(host)) = (&tab.view, address::host(&tab.url)) else { return };
        let now = self.store.settings.zoom.get(&host).copied().unwrap_or(1.0);
        let next = match step {
            1 => ZOOM_STEPS.iter().copied().find(|z| *z > now + 0.001).unwrap_or(5.0),
            -1 => ZOOM_STEPS.iter().rev().copied().find(|z| *z < now - 0.001).unwrap_or(0.3),
            _ => 1.0,
        };
        let _ = view.zoom(next);
        if next == 1.0 {
            self.store.settings.zoom.remove(&host);
        } else {
            self.store.settings.zoom.insert(host, next);
        }
        self.store.touch(File::Settings);
        self.changed = true;
    }

    fn open_urls(&mut self, urls: &[String]) {
        let id = match self.wins.iter().find(|w| w.host.id == self.focused && !w.host.private).or(self.wins.iter().find(|w| !w.host.private)) {
            Some(w) => w.host.id,
            None => match self.wins.first() {
                Some(w) => w.host.id,
                None => return,
            },
        };
        for url in urls {
            let url = address::resolve(url, &self.store.settings.engine);
            let blank = self.win(id).and_then(|w| w.tab(w.active)).filter(|t| t.url == HOME && t.earlier.is_empty()).map(|t| t.id);
            match blank {
                Some(tab) => self.go(id, tab, &url),
                None => drop(self.add_tab(id, &url, None, true)),
            }
        }
        if let Some(win) = self.win(id) {
            win.host.window.set_minimized(false);
            win.host.window.set_focus();
        }
    }

    // ---- Saving memory ----

    /// Only macOS needs a frequent tick, because WebKit does not report in-page address changes there.
    fn tick_length() -> Duration {
        Duration::from_secs(if cfg!(target_os = "macos") { 1 } else { 10 })
    }

    fn tick(&mut self) {
        self.last_tick = Instant::now();
        #[cfg(target_os = "macos")]
        self.poll();
        if self.last_sweep.elapsed() >= Duration::from_secs(10) || Self::tick_length() >= Duration::from_secs(10) {
            self.last_sweep = Instant::now();
            self.sweep();
            self.warm_pins();
            if self.session_changed {
                self.save_session();
            }
            self.store.flush();
            self.account_tick();
            self.update_tick();
        }
    }

    #[cfg(target_os = "macos")]
    fn poll(&mut self) {
        let mut messages = Vec::new();
        for win in &self.wins {
            let Some(tab) = win.tab(win.active) else { continue };
            let Some(view) = &tab.view else { continue };
            if tab.loading && !platform::is_loading(view) && tab.used.elapsed() > Duration::from_secs(2) {
                messages.push(Msg::LoadFailed(tab.id));
            } else if let Ok(url) = view.url()
                && url != tab.url
                && !url.is_empty()
                && !tab.loading
            {
                messages.push(Msg::Url(tab.id, url));
            }
        }
        for message in messages {
            let _ = self.proxy.send_event(message);
        }
    }

    /// Asks tabs that have been unused for long enough whether they can sleep.
    fn sweep(&mut self) {
        let Some((minutes, limit)) = self.store.settings.sleep_policy() else { return };
        let ready_pins = self.store.settings.ready_pins;
        if ready_pins {
            self.freeze_pins(FREEZE);
        }
        let mut idle: Vec<&Tab> = self
            .wins
            .iter()
            .flat_map(|w| w.tabs.iter().filter(|t| t.id != w.active))
            .filter(|t| !(t.pinned && ready_pins) && t.print.is_none() && t.view.is_some() && !(t.loading && t.used.elapsed() < STUCK) && !t.playing && !self.active_downloads.values().any(|d| *d == t.id))
            .collect();
        idle.sort_by_key(|t| t.used);
        let awake = self.wins.iter().flat_map(|w| &w.tabs).filter(|t| t.view.is_some() && !(t.pinned && ready_pins)).count();
        let over = awake.saturating_sub(limit);
        for (i, tab) in idle.into_iter().enumerate() {
            let unused = tab.used.elapsed();
            if unused >= Duration::from_secs(minutes * 60) || (i < over && unused >= Duration::from_secs(10)) {
                self.probe(tab);
            }
        }
    }

    /// Loads the next pinned tab ahead of time. One at a time, and only when nothing else loads,
    /// so that the page in front is not slowed down.
    fn warm_pins(&mut self) {
        if !self.store.settings.ready_pins || self.wins.iter().flat_map(|w| &w.tabs).any(|t| t.loading && t.used.elapsed() < STUCK) {
            return;
        }
        let next = self.wins.iter().find_map(|w| {
            let cold = |t: &&Tab| t.pinned && !t.rested && t.view.is_none() && t.problem.is_empty() && address::is_web(&t.url);
            w.tabs.iter().find(cold).map(|t| (w.host.id, t.id))
        });
        if let Some((win, id)) = next {
            self.warm(win, id);
        }
    }

    /// Loads a sleeping tab without showing it.
    fn warm(&mut self, win: WinId, id: TabId) {
        let Some(tab) = self.win(win).and_then(|w| w.tab(id)) else { return };
        if tab.view.is_some() || !address::is_web(&tab.url) {
            return;
        }
        self.wake(win, id);
        if let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(id)) {
            tab.quiet = true;
            if let Some(view) = &tab.view {
                platform::set_background(view, true);
            }
        }
        self.changed = true;
    }

    /// Pinned tabs that are kept ready stop working in the background, but come back at once.
    fn freeze_pins(&mut self, unused: Duration) {
        let downloads = &self.active_downloads;
        for win in &mut self.wins {
            for tab in win.tabs.iter_mut().filter(|t| t.pinned && t.id != win.active && !t.frozen && !t.loading && !t.playing && t.print.is_none()) {
                if tab.used.elapsed() >= unused
                    && !downloads.values().any(|d| *d == tab.id)
                    && let Some(view) = &tab.view
                {
                    platform::freeze(view);
                    tab.frozen = true;
                }
            }
        }
    }

    fn probe(&self, tab: &Tab) {
        let (proxy, id) = (self.proxy.clone(), tab.id);
        if let Some(view) = &tab.view {
            let _ = view.evaluate_script_with_callback(view::PROBE_SCRIPT, move |result| {
                let _ = proxy.send_event(Msg::Probe(id, result));
            });
        }
    }

    // ---- Messages ----

    pub fn handle(&mut self, target: &Target, msg: Msg) {
        match msg {
            Msg::Ui(win, text) => {
                if let Ok(command) = serde_json::from_str(&text) {
                    self.command(target, win, &command);
                }
            }
            Msg::Key(source, command) => {
                let win = match source {
                    Source::Ui(id) => Some(id),
                    Source::Tab(id) => self.owner(id),
                };
                if let Some(win) = win {
                    self.command(target, win, &command);
                }
            }
            Msg::SoftKey(source, command, tries) => {
                let id = match source {
                    Source::Ui(id) => self.win(id).map(|w| w.active),
                    Source::Tab(id) => Some(id),
                };
                let Some(id) = id else { return };
                let proxy = self.proxy.clone();
                let Some(view) = self.tab_mut(id).and_then(|t| t.view.as_ref()) else { return };
                let _ = view.evaluate_script_with_callback(view::KEY_SCRIPT, move |answer| {
                    let _ = proxy.send_event(Msg::KeyAnswer(id, command.clone(), tries, answer));
                });
            }
            Msg::KeyAnswer(id, command, tries, answer) => match answer.as_str() {
                "1" => {}
                // The key can arrive in the page after the question.
                "2" if tries < 8 => {
                    let proxy = self.proxy.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(25));
                        let _ = proxy.send_event(Msg::SoftKey(Source::Tab(id), command, tries + 1));
                    });
                }
                _ => {
                    if let Some(win) = self.owner(id) {
                        self.command(target, win, &command);
                    }
                }
            },
            Msg::Menu(text) => {
                if let Ok(command) = serde_json::from_str(&text) {
                    self.command(target, self.focused, &command);
                }
            }
            Msg::Title(id, title) => {
                let private = self.is_private(id);
                if let Some(tab) = self.tab_mut(id) {
                    tab.title = title.chars().take(300).collect();
                    let (url, title, loading) = (tab.url.clone(), tab.title.clone(), tab.loading);
                    // While a page loads, the address is still that of the page before it.
                    if !private && !loading && !title.is_empty() {
                        self.store.retitle(&url, &title);
                    }
                    self.session_changed = true;
                    if !loading {
                        self.scan(id);
                    }
                }
                self.changed = true;
            }
            Msg::Url(id, url) => self.url_changed(id, &url),
            Msg::Heading(id, url) => {
                if let Some(tab) = self.tab_mut(id) {
                    tab.started = url;
                }
            }
            Msg::Load(id, started, url) => self.load_changed(id, started, &url),
            Msg::Icon(id, icon) => {
                let icon: String = serde_json::from_str(&icon).unwrap_or_default();
                if let Some(tab) = self.tab_mut(id) {
                    tab.icon = if address::is_web(&icon) && icon.len() < 2000 { icon } else { String::new() };
                    self.changed = true;
                    self.session_changed = true;
                }
            }
            Msg::Audio(id) => {
                if let Some(tab) = self.tab_mut(id) {
                    tab.playing = tab.view.as_ref().is_some_and(platform::is_playing);
                    self.changed = true;
                }
            }
            Msg::Fullscreen(id, on) => {
                if let Some(win) = self.owner(id).and_then(|w| self.win_mut(w)) {
                    win.page_fullscreen = on;
                    win.host.window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
                    win.layout();
                }
            }
            Msg::Adopt { opener, id, url, background } => self.adopt(opener, id, &url, background),
            Msg::CloseTab(id) => {
                if self.active_downloads.values().any(|t| *t == id) {
                    self.orphans.insert(id);
                }
                // Pages often close themselves right after printing.
                if let Some(print) = self.tab_mut(id).and_then(|t| t.print.as_mut()) {
                    print.close = true;
                    return;
                }
                if let Some(win) = self.owner(id) {
                    self.close_tab(win, id);
                }
            }
            Msg::Scanned(id, answer) => {
                // The page may be gone by now, or another one.
                if let Some((url, why)) = crime::scan(&answer).filter(|(url, _)| self.tab_mut(id).is_some_and(|t| t.view.is_some() && t.url == *url)) {
                    self.show_crime(id, url, why);
                }
            }
            Msg::Crashed(id) => self.fail(id, "crash"),
            Msg::Crime { id, url, popup } => self.crime(id, url, popup),
            Msg::CrimeFrame(id, url, is_frame) => {
                if let Some(tab) = self.tab_mut(id).filter(|t| t.stopped == url) {
                    tab.stopped.clear();
                    if let Some(why) = crime::why(&url).filter(|_| !is_frame) {
                        self.show_crime(id, url, why);
                    }
                }
            }
            #[cfg(target_os = "macos")]
            Msg::LoadFailed(id) => {
                if self.active_downloads.values().any(|t| *t == id) {
                    if let Some(tab) = self.tab_mut(id) {
                        tab.loading = false;
                    }
                    self.changed = true;
                } else {
                    self.fail(id, "error");
                }
            }
            Msg::Probe(id, text) => {
                let state: Value = serde_json::from_str(&text).unwrap_or_default();
                let active = self.wins.iter().any(|w| w.active == id);
                let busy = state["dirty"] != json!(false) || state["playing"] != json!(false);
                if !active && !busy {
                    self.sleep(id, state["x"].as_f64().zip(state["y"].as_f64()));
                }
            }
            Msg::DownloadStart { tab, id, url, path } => self.download_started(tab, id, url, path),
            Msg::DownloadEnd { url, path, ok } => self.download_ended(&url, path, ok),
            Msg::Kept(id, ok) => self.download_kept(id, ok),
            Msg::Checked(id, verdict) => self.download_checked(id, verdict),
            Msg::JobCookies(id, cookies) => self.job_cookies(id, cookies),
            Msg::JobDone(id, outcome) => self.job_done(id, outcome),
            Msg::Media(id, url, page) => {
                let found = self.tab_mut(id).is_some_and(|t| t.found_media(&url, &page));
                self.changed |= found;
            }
            Msg::FilterReady => {
                for view in self.wins.iter().flat_map(|w| &w.tabs).filter_map(|t| t.view.as_ref()) {
                    platform::apply_filter(view);
                }
                if let Some((win, tab)) = self.reload_when_filtered.take() {
                    self.reload(win, tab, false);
                }
            }
            Msg::Account(win, answer) => self.account_answer(win, answer),
            #[cfg(windows)]
            Msg::Page(id, _, body) if body == platform::PRINT_MESSAGE => {
                if let Some(win) = self.in_front(id) {
                    self.print(win, id);
                }
            }
            Msg::Page(id, url, body) => {
                self.page_message(id, &url, &body);
                // A password field may come long after the page.
                if body == r#"{"k":"field"}"# {
                    self.scan(id);
                }
            }
            Msg::Update(news) => self.update_news(news),
            Msg::Offer(id) => self.offer(id),
            Msg::OfferAnswer(id, left) => self.offer_answer(id, left),
            Msg::Pdf(id, kind, answer) => self.pdf_answer(id, kind, answer),
            Msg::PdfDropped(id, path, at) => self.pdf_dropped(id, path, at),
            Msg::PdfSaved { tab, path, whole, then, error } => self.pdf_saved(tab, path, whole, then, error),
            Msg::Sheets(id, path, ok) => self.sheets_made(id, path, ok),
            #[cfg(windows)]
            Msg::PrintViewer(id, session, frame) => self.print_viewer(id, session, frame),
            #[cfg(windows)]
            Msg::PrintFrame(id, url) => self.print_frame(id, url),
            #[cfg(windows)]
            Msg::PrintFile(id, path) => self.print_file(id, path),
            Msg::Print(win, kind, answer) => self.print_answer(win, kind, &answer),
            Msg::Again(win, command) => self.command(target, win, &command),
            Msg::ForgetCopied => self.forget_copied(),
            Msg::Capture { tab, full, path } => self.capture_now(tab, full, path),
            Msg::Captured { win, id, error } => self.captured(win, id, error),
            Msg::Open(urls) => {
                if urls.is_empty() {
                    self.open_window(target, false, SavedWindow { tabs: vec![self.home_tab()], active: 0 });
                } else {
                    self.open_urls(&urls);
                }
            }
            #[cfg(feature = "testing")]
            Msg::Test(line) => self.test(target, &line),
        }
    }

    fn is_private(&self, tab: TabId) -> bool {
        self.wins.iter().find(|w| w.tab(tab).is_some()).is_none_or(|w| w.host.private)
    }

    fn url_changed(&mut self, id: TabId, url: &str) {
        let private = self.is_private(id);
        let Some(tab) = self.tab_mut(id) else { return };
        if url.is_empty() || tab.view.is_none() || tab.url == url {
            return;
        }
        // The empty document a new view starts with is not a page the user visited.
        if url == "about:blank" && tab.loading {
            return;
        }
        let title = tab.title.clone();
        let loading = tab.loading;
        tab.moved(url);
        // Pages that change their address without loading, such as video sites, count as visits too.
        if !private && !loading && view::is_recordable(url) {
            self.store.visit(url, &title);
        }
        self.changed = true;
        self.session_changed = true;
    }

    fn load_changed(&mut self, id: TabId, started: bool, url: &str) {
        let private = self.is_private(id);
        let zooms = self.store.settings.zoom.clone();
        let proxy = self.proxy.clone();
        let Some(tab) = self.tab_mut(id) else { return };
        if tab.view.is_none() {
            return;
        }
        // On macOS and Linux nothing stopped the way there, because a frame in the page may have been going.
        if started && let Some(why @ Why::Gambling) = crime::why(url) {
            return self.show_crime(id, url.into(), why);
        }
        tab.loading = started;
        tab.problem = "";
        if started {
            tab.used = Instant::now();
            tab.frozen = false;
            tab.has_login = false;
            tab.media.clear();
            tab.protected = false;
            tab.stopped.clear();
            tab.started = url.into();
            if !url.is_empty() && address::host(url) != address::host(&tab.url) {
                tab.icon.clear();
            }
        } else {
            if !url.is_empty() {
                tab.moved(url);
            }
            if let Some((x, y)) = tab.scroll.take() {
                tab.run(&format!("scrollTo({x},{y})"));
            }
            if let Some(view) = &tab.view {
                let zoom = address::host(&tab.url).and_then(|h| zooms.get(&h).copied()).unwrap_or(1.0);
                let _ = view.zoom(zoom);
                let _ = view.evaluate_script_with_callback(view::ICON_SCRIPT, move |icon| {
                    let _ = proxy.send_event(Msg::Icon(id, icon));
                });
            }
            // An empty address means nothing was shown, for example because the link was a download.
            let title = tab.title.clone();
            let quiet = std::mem::take(&mut tab.quiet);
            if !private && !quiet && view::is_recordable(url) {
                self.store.visit(url, &title);
            }
            self.warm_pins();
        }
        // The script knows the setting from when the view was made.
        let blocks = self.blocks_on(url);
        if let Some(tab) = self.tab_mut(id) {
            tab.run(&view::ads(blocks));
        }
        if !started {
            self.scan(id);
        }
        self.changed = true;
        self.session_changed = true;
    }

    fn fail(&mut self, id: TabId, problem: &'static str) {
        let Some(tab) = self.tab_mut(id) else { return };
        if !tab.stopped.is_empty() {
            let url = std::mem::take(&mut tab.stopped);
            if let Some(why) = crime::why(&url) {
                return self.show_crime(id, url, why);
            }
        }
        tab.drop_view();
        if std::mem::take(&mut tab.quiet) {
            // It gets another chance when the user opens it.
            tab.rested = true;
        } else {
            tab.problem = problem;
        }
        self.changed = true;
    }

    /// The engines of macOS and Linux do not say whether a frame inside the page was going there. The page itself
    /// is not to blame for that, and the frame just stays empty.
    fn crime(&mut self, id: TabId, url: String, popup: bool) {
        let Some(why) = crime::why(&url) else { return };
        if popup {
            let Some(win) = self.owner(id) else { return };
            if let Some(new) = self.add_tab(win, HOME, Some(id), true) {
                self.show_crime(new, url, why);
            }
            return;
        }
        let proxy = self.proxy.clone();
        let Some(tab) = self.tab_mut(id) else { return };
        // A tab that was only now on its way there may have no page yet, which would never answer.
        if cfg!(windows) || url::Url::parse(&tab.url).is_ok_and(|to| to.as_str() == url) {
            return self.show_crime(id, url, why);
        }
        let Some(view) = &tab.view else { return };
        let script = format!("[...document.querySelectorAll('iframe,frame')].some(f=>f.src==={})", json!(url));
        tab.stopped.clone_from(&url);
        let _ = view.evaluate_script_with_callback(&script, move |found| {
            let _ = proxy.send_event(Msg::CrimeFrame(id, url.clone(), found == "true"));
        });
    }

    /// Has the page looked at, for gambling and for what IngUn Antivirus gave rules for.
    fn scan(&mut self, id: TabId) {
        if !crime::scans() {
            return;
        }
        let proxy = self.proxy.clone();
        let Some(view) = self.tab_mut(id).filter(|t| address::is_web(&t.url)).and_then(|t| t.view.as_ref()) else { return };
        let _ = view.evaluate_script_with_callback(view::PAGE_SCAN, move |answer| {
            let _ = proxy.send_event(Msg::Scanned(id, answer));
        });
    }

    fn show_crime(&mut self, id: TabId, url: String, why: Why) {
        let Some(tab) = self.tab_mut(id) else { return };
        let before = std::mem::replace(&mut tab.url, url);
        tab.drop_view();
        if before != tab.url && before != HOME {
            tab.earlier.push(before);
        }
        tab.title.clear();
        tab.icon.clear();
        tab.quiet = false;
        tab.problem = "crime";
        tab.why = why.to_json();
        self.changed = true;
        self.session_changed = true;
        if let Some(win) = self.owner(id) {
            self.show_again(win, id);
        }
    }

    fn adopt(&mut self, opener: TabId, id: TabId, url: &str, background: bool) {
        let Some(view) = view::take_adopted(id) else { return };
        let Some(win) = self.owner(opener) else { return };
        platform::apply_filter(&view);
        platform::set_background(&view, background);
        let mut tab = Tab::new(id, if url.is_empty() { "about:blank" } else { url });
        tab.opener = Some(opener);
        tab.loading = !url.is_empty() && url != "about:blank";
        tab.trail = vec![tab.url.clone()];
        tab.view = Some(view);
        let Some(w) = self.win_mut(win) else { return };
        let at = (w.index(opener) + 1).max(w.tabs.iter().filter(|t| t.pinned).count());
        w.tabs.insert(at, tab);
        self.changed = true;
        self.session_changed = true;
        if !background {
            self.select(win, id);
        }
    }

    // ---- Interface ----

    /// Sends each interface what it draws, once per batch of events.
    pub fn sync(&mut self) {
        if !std::mem::take(&mut self.changed) {
            return;
        }
        let downloads: Vec<_> = self.wins.iter().map(|w| self.running_downloads(w)).collect();
        let settings = json!({
            "theme": self.store.settings.theme,
            "thai": self.thai(),
            "bookmarkBar": self.store.settings.bookmark_bar,
            "block": self.store.settings.block,
            "thumbs": self.store.settings.pdf_thumbs,
        });
        let update = self.updates.state();
        let consent = [false, true].map(|private| self.consent_state(private));
        let media: Vec<_> = self.wins.iter().map(|w| w.tab(w.active).map_or(0, |t| self.media_count(t))).collect();
        for ((win, downloads), media) in self.wins.iter_mut().zip(downloads).zip(media) {
            let Some(tab) = win.tab(win.active) else { continue };
            let host = address::host(&tab.url).unwrap_or_default();
            let state = json!({
                "type": "state",
                "private": win.host.private,
                "active": win.active,
                "tabs": win.tabs.iter().map(|t| json!({
                    "id": t.id, "url": t.url, "title": t.title, "icon": t.icon, "loading": t.loading,
                    "pinned": t.pinned, "muted": t.muted, "playing": t.playing,
                    "asleep": t.view.is_none() && t.pdf.is_none() && !address::is_internal(&t.url) && t.problem.is_empty(),
                })).collect::<Vec<_>>(),
                "url": tab.url,
                "problem": tab.problem,
                "why": if tab.problem == "crime" { &tab.why } else { &Value::Null },
                "pdf": tab.pdf.as_ref().map_or(0, document::Shown::turn),
                "print": tab.print.is_some(),
                "printsFile": tab.prints_file(),
                "edited": tab.edited(),
                "back": tab.can_go_back(),
                "forward": tab.can_go_forward(),
                "bookmarked": self.store.is_bookmarked(&tab.url),
                "zoom": self.store.settings.zoom.get(&host).copied().unwrap_or(1.0),
                "login": self.account.state_for(&tab.url, tab.has_login),
                "blockHere": !self.store.settings.block_off.contains(&host),
                "bookmarks": if self.store.settings.bookmark_bar { &self.store.bookmarks[..self.store.bookmarks.len().min(40)] } else { &[] },
                "downloads": downloads,
                "news": win.news,
                "media": media,
                "overlay": platform::OVERLAY,
                "update": update,
                "consent": consent[usize::from(win.host.private)],
                "settings": settings,
            });
            let title = if tab.title.is_empty() { "IngUn Browser".into() } else { format!("{} - IngUn Browser", tab.title) };
            let text = state.to_string();
            if win.ready && text != win.last_state {
                win.host.window.set_title(&title);
                win.send(&state);
                win.last_state = text;
            }
            if win.ready && std::mem::take(&mut win.started) {
                win.send(&json!({"type": "started"}));
            }
        }
        self.update_ready();
    }

    /// Updates an open built-in page after its data changed.
    fn refresh(&self, page: &str) {
        if page == "downloads" {
            self.refresh_shelf();
        }
        for win in &self.wins {
            if win.tab(win.active).is_some_and(|t| t.url == format!("ingun:{page}")) {
                self.send_data(win, page);
            }
        }
    }

    fn send_data(&self, win: &Win, page: &str) {
        let s = &self.store;
        let items = match page {
            "home" => json!({
                "sites": s.top_sites(8).iter().map(|(url, host)| json!({"url": url, "title": host})).collect::<Vec<_>>(),
                // Only a new profile asks whether to bring data along.
                "sources": if s.history.len() < 5 && s.bookmarks.is_empty() { import::sources() } else { Vec::new() },
            }),
            "bookmarks" => json!(s.bookmarks),
            "downloads" => self.download_items(win, usize::MAX),
            "history" => {
                let words: Vec<String> = win.query.to_lowercase().split_whitespace().map(str::to_owned).collect();
                json!(
                    s.history.iter().rev()
                        .filter(|v| words.iter().all(|w| v.url.to_lowercase().contains(w) || v.title.to_lowercase().contains(w)))
                        .take(300)
                        .collect::<Vec<_>>()
                )
            }
            "account" => self.account_data(),
            "settings" => json!({
                "values": s.settings,
                "addons": addons::ALL.iter().map(|a| json!([a.id, platform::addon(a).is_some()])).collect::<Vec<_>>(),
                "engines": address::ENGINES.iter().map(|e| json!([e.0, e.1])).collect::<Vec<_>>(),
                "account": self.account.exists(),
                "sources": import::sources(),
                "downloadDir": view::download_dir(&s.settings),
                "version": env!("CARGO_PKG_VERSION"),
                "engine": wry::webview_version().unwrap_or_default(),
                "system": std::env::consts::OS,
            }),
            _ => return,
        };
        win.send(&json!({"type": "data", "page": page, "items": items}));
    }

    /// Runs a command from the interface, a shortcut or a menu.
    fn command(&mut self, target: &Target, win: WinId, command: &Value) {
        if self.keeps_edits(win, command) {
            return;
        }
        self.uncover(win, command);
        let engine = self.store.settings.engine.clone();
        let Some(w) = self.win_mut(win) else { return };
        let active = w.active;
        let id = command["id"].as_u64().map_or(active, |i| i as TabId);
        let text = |key: &str| command[key].as_str().unwrap_or_default();
        match text("c") {
            "ready" => {
                w.ready = true;
                self.changed = true;
                let thai = text("lang").to_lowercase().starts_with("th");
                if thai != self.system_thai {
                    self.system_thai = thai;
                    self.rebuild_menu_bar();
                }
                if let Some(w) = self.win_mut(win) {
                    w.last_state.clear();
                }
                self.look_for_wish();
                self.show_question(win);
                self.warm_pins();
            }
            "layout" => {
                w.top = command["top"].as_f64().unwrap_or(84.0);
                w.shift = command["shift"].as_f64().unwrap_or(0.0);
                w.layout();
            }
            "new" => {
                let url = self.home();
                self.add_tab(win, &url, None, true);
                if url == HOME {
                    self.ask_ui(win, "focusUrl");
                }
            }
            "open" => {
                // Built-in pages reuse their tab, and other links open in a new one.
                let url = address::resolve(text("url"), &engine);
                match w.tabs.iter().find(|t| t.url == url && address::is_internal(&url)).map(|t| t.id) {
                    Some(open) => self.select(win, open),
                    None if address::is_internal(&url) && w.tab(active).is_some_and(|t| t.url == HOME) => self.go(win, active, &url),
                    None => {
                        let show = !command["background"].as_bool().unwrap_or(false);
                        self.add_tab(win, &url, Some(active), show);
                    }
                }
            }
            "go" => {
                let url = address::resolve(text("text"), &engine);
                self.go(win, id, &url);
            }
            "window" => {
                self.note_size();
                self.open_window(target, false, SavedWindow { tabs: vec![self.home_tab()], active: 0 });
            }
            "private" => {
                self.note_size();
                self.open_window(target, true, SavedWindow::default());
            }
            "close" => self.close_tab(win, id),
            "closeOthers" => {
                let others: Vec<TabId> = w.tabs.iter().filter(|t| t.id != id && !t.pinned).map(|t| t.id).collect();
                self.select(win, id);
                for other in others {
                    self.close_tab(win, other);
                }
            }
            "closeWindow" => self.remove_window(win),
            "quit" => self.quit(),
            "reopen" => {
                if let Some((index, saved)) = w.closed.pop() {
                    let tab = Tab::from_saved(&saved);
                    let id = tab.id;
                    w.tabs.insert(index.min(w.tabs.len()), tab);
                    self.select(win, id);
                }
            }
            "duplicate" => {
                if let Some(url) = w.tab(id).map(|t| t.url.clone()) {
                    self.add_tab(win, &url, Some(id), true);
                }
            }
            "select" => self.select(win, id),
            "next" | "prev" => {
                let count = w.tabs.len();
                let step = if text("c") == "next" { 1 } else { count - 1 };
                let next = w.tabs[(w.index(active) + step) % count].id;
                self.select(win, next);
            }
            "nth" => {
                // As in Firefox, 9 is the last tab.
                let n = command["n"].as_u64().unwrap_or(1) as usize;
                let tab = if n == 9 { w.tabs.last() } else { w.tabs.get(n.saturating_sub(1)) };
                if let Some(id) = tab.map(|t| t.id) {
                    self.select(win, id);
                }
            }
            "move" => {
                let from = w.index(id);
                let tab = w.tabs.remove(from);
                let pinned = w.tabs.iter().filter(|t| t.pinned).count();
                let to = command["to"].as_u64().unwrap_or(0) as usize;
                let to = if tab.pinned { to.min(pinned) } else { to.clamp(pinned, w.tabs.len()) };
                w.tabs.insert(to, tab);
                self.changed = true;
                self.session_changed = true;
            }
            "pin" => {
                let from = w.index(id);
                let mut tab = w.tabs.remove(from);
                tab.pinned = !tab.pinned;
                let to = w.tabs.iter().filter(|t| t.pinned).count();
                w.tabs.insert(to, tab);
                self.changed = true;
                self.session_changed = true;
            }
            "mute" => {
                if let Some(tab) = w.tab_mut(id) {
                    tab.muted = !tab.muted;
                    if let Some(view) = &tab.view {
                        platform::set_muted(view, tab.muted);
                    }
                    self.changed = true;
                }
            }
            // The pointer rests on a sleeping tab: it is probably about to be clicked.
            "warm" => self.warm(win, id),
            "sleep" => {
                if let Some(tab) = w.tab_mut(id) {
                    tab.rested = true;
                }
                if id != active {
                    self.sleep(id, None);
                } else if let Some(other) = w.tabs.iter().filter(|t| t.id != id).max_by_key(|t| t.used).map(|t| t.id) {
                    self.select(win, other);
                    self.sleep(id, None);
                }
            }
            "back" => self.back(win, id),
            "fwd" => {
                if let Some(view) = w.tab(id).and_then(|t| t.view.as_ref()) {
                    let _ = view.go_forward();
                }
            }
            "home" => {
                let url = self.home();
                self.go(win, id, &url);
            }
            "reload" => self.reload(win, id, false),
            // Back from the warning, wherever that is, or past it.
            "leaveCrime" if w.tab(id).is_some_and(|t| t.can_go_back()) => self.back(win, id),
            "leaveCrime" => self.go(win, id, HOME),
            "passCrime" => {
                if let Some(url) = w.tab(id).filter(|t| t.problem == "crime").map(|t| t.url.clone()) {
                    crime::allow(&url);
                    self.reload(win, id, false);
                }
            }
            "hardReload" => self.reload(win, id, true),
            "stop" => {
                if let Some(tab) = w.tab_mut(id) {
                    tab.run("stop()");
                    tab.loading = false;
                    self.changed = true;
                }
            }
            "zoomIn" => self.zoom(win, 1),
            "zoomOut" => self.zoom(win, -1),
            "zoomReset" => self.zoom(win, 0),
            "pdf" => self.pdf_command(win, command),
            "print" => self.print(win, id),
            "printing" => self.print_command(win, command),
            "source" => {
                if let Some(url) = w.tab(id).map(|t| t.url.clone()).filter(|u| cfg!(windows) && address::is_web(u)) {
                    self.add_tab(win, &format!("view-source:{url}"), Some(id), true);
                }
            }
            "devtools" => {
                if let Some(view) = w.tab(id).and_then(|t| t.view.as_ref()) {
                    view.open_devtools();
                }
            }
            "fullscreen" => {
                let on = w.host.window.fullscreen().is_none();
                w.page_fullscreen = false;
                w.host.window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
            }
            "focusUrl" | "find" | "findNext" | "findPrev" => self.ask_ui(win, text("c")),
            "search" => {
                if let Some(tab) = w.tab(active) {
                    let query = Value::from(text("text"));
                    let back = command["back"].as_bool().unwrap_or(false);
                    if command["fresh"].as_bool().unwrap_or(false) {
                        tab.run("getSelection().removeAllRanges()");
                    }
                    tab.run(&format!("window.find({query},false,{back},true,false,true)"));
                }
            }
            "focusUi" => drop(w.ui.focus()),
            "fill" => self.fill(win, active, None),
            "focusPage" => {
                if let Some(view) = w.tab(active).and_then(|t| t.view.as_ref()) {
                    let _ = view.focus();
                }
            }
            "suggest" => {
                let query = text("text");
                let items: Vec<Value> = self
                    .store
                    .suggest(query, 7)
                    .into_iter()
                    .map(|(kind, url, title)| json!({"kind": kind, "url": url, "title": title}))
                    .collect();
                let resolved = address::resolve(query, &engine);
                let is_search = resolved == address::search(query.trim(), &engine);
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "suggest", "text": query, "search": is_search, "items": items}));
                }
            }
            "menu" => {
                // A private address stays out of the other app's list of recent files.
                let media = !w.host.private && w.tab(active).is_some_and(|t| addons::plays(&t.url));
                let zoom = w.tab(active).and_then(|t| address::host(&t.url)).and_then(|h| self.store.settings.zoom.get(&h).copied());
                let play = media && addons::ready(&self.store.settings.addons_off).contains(&"media");
                let menu = menu::main(self.thai(), zoom.unwrap_or(1.0), play);
                self.focused = win;
                if let Some(w) = self.win(win) {
                    platform::show_menu(&w.host.window, &menu);
                }
            }
            "tabMenu" => {
                let many = w.tabs.len() > 1;
                if let Some(facts) =
                    w.tab(id).map(|t| menu::TabFacts { pinned: t.pinned, muted: t.muted, awake: t.view.is_some() && many, many })
                {
                    let menu = menu::tab(self.thai(), id, &facts);
                    self.focused = win;
                    if let Some(w) = self.win(win) {
                        platform::show_menu(&w.host.window, &menu);
                    }
                }
            }
            "playPage" => {
                if let Some(url) = w.tab(active).map(|t| t.url.clone()).filter(|u| addons::plays(u)) {
                    addons::run("play", &url, &self.store.settings.addons_off);
                }
            }
            "mediaMenu" => {
                self.focused = win;
                self.media_menu(win);
            }
            "mediaGet" => self.get_media(win, id, text("url")),
            "downloader" => self.downloader_command(command),
            "captureMenu" => {
                let menu = menu::capture(self.thai());
                self.focused = win;
                if let Some(w) = self.win(win).filter(|w| w.tab(active).is_some_and(|t| t.view.is_some())) {
                    platform::show_menu(&w.host.window, &menu);
                }
            }
            "capture" => self.capture(win, command["full"].as_bool().unwrap_or(false), text("as") == "pdf"),
            "editMenu" => {
                let on = |key: &str| command[key].as_bool().unwrap_or(false);
                let facts = menu::EditFacts { selected: on("selected"), empty: on("empty"), address: on("address"), pasteable: platform::read_clipboard().is_some() };
                let menu = menu::edit(self.thai(), &facts);
                self.focused = win;
                if let Some(w) = self.win(win) {
                    platform::show_menu(&w.host.window, &menu);
                }
            }
            "edit" => {
                let pasted = if text("do").starts_with("paste") { platform::read_clipboard().unwrap_or_default() } else { String::new() };
                w.send(&json!({"type": "edit", "do": text("do"), "text": pasted}));
            }
            "copy" => platform::write_clipboard(text("text")),
            "data" => {
                w.query = text("text").into();
                if let Some(w) = self.win(win) {
                    self.send_data(w, text("page"));
                }
            }
            "bookmark" => {
                if let Some((url, title)) = w.tab(id).map(|t| (t.url.clone(), t.title.clone())).filter(|(u, _)| !address::is_internal(u)) {
                    if self.store.is_bookmarked(&url) {
                        self.store.bookmarks.retain(|b| b.url != url);
                    } else {
                        let title = if title.is_empty() { url.clone() } else { title };
                        self.store.bookmarks.push(Bookmark { url, title });
                    }
                    self.bookmarks_changed();
                }
            }
            "bookmarkRemove" => {
                self.store.bookmarks.retain(|b| b.url != text("url"));
                self.bookmarks_changed();
            }
            "bookmarkEdit" => {
                if let Some(b) = self.store.bookmarks.iter_mut().find(|b| b.url == text("url")) {
                    b.title = text("title").into();
                }
                self.bookmarks_changed();
            }
            "bookmarkImport" => {
                let found = command["items"].as_array().into_iter().flatten().filter_map(|item| {
                    let url = item["url"].as_str()?;
                    let title = item["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(url);
                    Some(Bookmark { url: url.into(), title: title.into() })
                });
                self.add_bookmarks(found.collect());
            }
            "bookmarkExport" => self.export_bookmarks(),
            "bookmarkBar" => {
                self.store.settings.bookmark_bar = !self.store.settings.bookmark_bar;
                self.settings_changed();
            }
            "historyRemove" => {
                self.store.history.retain(|v| v.url != text("url"));
                self.store.touch(File::History);
                self.refresh("history");
            }
            "clear" => self.clear(command),
            "shelf" | "downloadOpen" | "downloadShow" | "downloadGive" | "downloadStop" | "downloadHand" | "downloadKeep" | "downloadRemove" => self.download_command(win, command),
            "pickFolder" => {
                let host = w.host.clone();
                if let Some(folder) = platform::pick_folder(&host.window, &view::download_dir(&self.store.settings)) {
                    self.set("download_dir", &json!(folder));
                }
            }
            #[cfg(feature = "testing")]
            "nextPick" => self.picks.push(command["path"].as_str().map(PathBuf::from)),
            "set" => self.set(text("key"), &command["value"]),
            "account" => self.account_command(win, command),
            "login" => self.offer_command(win, command),
            "import" => self.import_command(win, command),
            "blockHere" => {
                if let Some(host) = w.tab(active).and_then(|t| address::host(&t.url)) {
                    let off = &mut self.store.settings.block_off;
                    match off.iter().position(|h| *h == host) {
                        Some(i) => drop(off.remove(i)),
                        None => off.push(host),
                    }
                    self.settings_changed();
                    self.reload_when_filtered = Some((win, active));
                    platform::prepare_filter(&self.store.settings, &self.proxy);
                    self.blocking_changed();
                }
            }
            "consent" => self.consent_command(win, command),
            "update" => self.update_command(win, command),
            #[cfg(target_os = "linux")]
            "defaultBrowser" => {
                let ok = platform::make_default_browser();
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "madeDefault", "ok": ok}));
                }
            }
            #[cfg(not(target_os = "linux"))]
            "defaultBrowser" => platform::default_browser_settings(),
            _ => {}
        }
    }

    fn ask_ui(&self, win: WinId, what: &str) {
        if let Some(w) = self.win(win) {
            let _ = w.ui.focus();
            w.send(&json!({"type": what}));
        }
    }

    fn bookmarks_changed(&mut self) {
        self.store.touch(File::Bookmarks);
        self.backup_soon();
        self.changed = true;
        self.refresh("bookmarks");
    }

    fn settings_changed(&mut self) {
        running::ask(self.holds_downloads());
        self.protect();
        self.store.touch(File::Settings);
        self.backup_soon();
        self.changed = true;
        self.refresh("settings");
    }

    fn protect(&self) {
        crime::avoid_gambling(self.store.settings.gambling);
        antivirus::turn(!self.store.settings.addons_off.iter().any(|a| a == "antivirus"));
    }

    fn set(&mut self, key: &str, value: &Value) {
        let mut all = serde_json::to_value(&self.store.settings).unwrap_or_default();
        // What the user agreed to only changes through the question about it.
        if matches!(key, "zoom" | "consent" | "downloader") || key == "block_off" && !value.is_array() || all.get(key).is_none() {
            return;
        }
        all[key] = value.clone();
        // A value of the wrong type leaves the settings as they were.
        let Ok(settings) = serde_json::from_value(all) else { return };
        self.store.settings = settings;
        match key {
            "theme" => {
                for win in &self.wins {
                    win.host.window.set_theme(self.theme());
                }
                self.apply_theme();
            }
            "lang" => self.rebuild_menu_bar(),
            "block" | "block_off" => {
                platform::prepare_filter(&self.store.settings, &self.proxy);
                self.blocking_changed();
            }
            "download_dir" => {
                for win in &self.wins {
                    win.host.download_dir.replace(view::download_dir(&self.store.settings));
                }
            }
            _ => {}
        }
        self.settings_changed();
    }

    fn clear(&mut self, what: &Value) {
        let on = |key: &str| what[key].as_bool().unwrap_or(false);
        if on("history") {
            self.store.history.clear();
            self.store.touch(File::History);
            for win in &mut self.wins {
                win.closed.clear();
            }
        }
        if on("downloads") {
            self.store.downloads.retain(|d| d.state == "active");
            self.store.touch(File::Downloads);
        }
        if on("site") {
            // Any normal view clears the whole profile. The interface shares it except on Linux.
            let views = self.wins.iter().filter(|w| !w.host.private);
            for view in views.flat_map(|w| std::iter::once(&w.ui).chain(w.tabs.iter().filter_map(|t| t.view.as_ref()))) {
                let _ = view.clear_all_browsing_data();
            }
        }
        for page in ["history", "downloads", "home"] {
            self.refresh(page);
        }
        self.store.flush();
        self.changed = true;
    }

    fn export_bookmarks(&mut self) {
        let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        let mut html = String::from(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
        );
        for b in &self.store.bookmarks {
            html += &format!("<DT><A HREF=\"{}\">{}</A>\n", escape(&b.url), escape(&b.title));
        }
        html += "</DL><p>\n";
        let path = view::download_dir(&self.store.settings).join("ingun-bookmarks.html");
        match std::fs::write(&path, html) {
            Ok(()) => platform::reveal(&path),
            Err(e) => eprintln!("could not export bookmarks: {e}"),
        }
    }

    /// `{"c":...}` runs a command, `{"dump":true}` prints the state and `{"eval":...}` asks the page
    /// (or, with `"ui":true`, the interface). Each answer is one line of JSON on stdout.
    #[cfg(feature = "testing")]
    fn test(&mut self, target: &Target, line: &str) {
        let Ok(command) = serde_json::from_str::<Value>(line) else { return };
        let Some(win) = self.wins.iter().find(|w| w.host.id == self.focused).or(self.wins.first()) else {
            println!("{{\"ready\":false}}");
            return;
        };
        if let Some(script) = command["eval"].as_str() {
            #[cfg(windows)]
            if command["viewer"] == json!(true)
                && let Some(view) = win.tab(win.active).and_then(|t| t.view.as_ref())
            {
                return platform::ask_viewer(&wry::WebViewExtWindows::webview(view), script);
            }
            let view = if command["ui"] == json!(true) { Some(&win.ui) } else { win.tab(win.active).and_then(|t| t.view.as_ref()) };
            let answered = view.map(|v| v.evaluate_script_with_callback(script, |r| println!("{{\"eval\":{}}}", if r.is_empty() { "null" } else { &r })));
            if !matches!(answered, Some(Ok(()))) {
                println!("{{\"eval\":null,\"error\":\"no view\"}}");
            }
        } else if command["dump"].is_boolean() {
            let state: Value = serde_json::from_str(&win.last_state).unwrap_or_default();
            println!("{}", json!({
                "dump": state, "windows": self.wins.len(), "size": win.host.size(), "maximized": win.host.window.is_maximized(),
                "awake": self.wins.iter().flat_map(|w| &w.tabs).filter(|t| t.view.is_some()).count(),
                "history": self.store.history, "downloads": self.store.downloads, "top": win.top,
                "ready": win.ready,
                "frozen": self.wins.iter().flat_map(|w| &w.tabs).filter(|t| t.frozen).count(),
            }));
        } else if let Some(on) = command["maximize"].as_bool() {
            win.host.window.set_maximized(on);
        } else if command["freeze"].is_boolean() {
            self.freeze_pins(Duration::ZERO);
        } else if command["sweep"].is_boolean() {
            for tab in self.wins.iter().flat_map(|w| w.tabs.iter().filter(|t| t.id != w.active)) {
                self.probe(tab);
            }
        } else {
            let win = win.host.id;
            self.command(target, win, &command);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trail_follows_back_and_survives_sleep() {
        let mut tab = Tab::new(1, "a");
        tab.trail = vec!["a".into()];
        tab.moved("b");
        tab.moved("c");
        tab.moved("b");
        assert_eq!(tab.trail, ["a", "b"]);
        tab.drop_view();
        assert_eq!(tab.earlier, ["a"]);
        assert_eq!(tab.url, "b");
        assert!(tab.can_go_back());
    }
}
