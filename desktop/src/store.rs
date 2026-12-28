//! Settings, history, bookmarks, downloads and the last session, kept as small JSON files.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const HISTORY_LIMIT: usize = 5000;
const DOWNLOAD_LIMIT: usize = 200;

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// system, light or dark
    pub theme: String,
    /// auto, th or en
    pub lang: String,
    pub engine: String,
    /// Empty means the built-in start page.
    pub homepage: String,
    pub restore: bool,
    /// max, balanced or off
    pub memory: String,
    /// Load pinned tabs at the start and keep them loaded.
    pub ready_pins: bool,
    pub block: bool,
    /// Ask before gambling sites.
    pub gambling: bool,
    /// Sites where blocking is turned off.
    pub block_off: Vec<String>,
    pub bookmark_bar: bool,
    /// Windows open as large as the screen allows, until the user leaves one at another size.
    pub maximized: bool,
    /// Small pictures of the pages next to a PDF.
    pub pdf_thumbs: bool,
    /// Whether the user lets the browser keep passwords and keys: "yes", "no" or empty until they were asked.
    pub consent: String,
    /// Empty means the system download folder.
    pub download_dir: String,
    /// Ask where each file goes, starting in the folder that was chosen last.
    pub ask_where: bool,
    /// Ask about every program that Windows holds back, also when IngUn Antivirus could decide.
    pub ask_programs: bool,
    pub last_dir: String,
    /// Other IngUn apps that the user does not want to use from the browser.
    pub addons_off: Vec<String>,
    /// Whether IngUn Downloader takes over downloads: "always", "choose" for only when the user picks it, "no", or empty
    /// until the user was asked.
    pub downloader: String,
    /// Where the encrypted copy of the account goes. Empty means there is none.
    pub backup_file: String,
    /// Zoom per site, 1.0 is not stored.
    pub zoom: HashMap<String, f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            lang: "auto".into(),
            engine: "google".into(),
            homepage: String::new(),
            restore: true,
            memory: "balanced".into(),
            ready_pins: true,
            block: true,
            gambling: true,
            block_off: Vec::new(),
            bookmark_bar: true,
            maximized: true,
            pdf_thumbs: true,
            consent: String::new(),
            download_dir: String::new(),
            ask_where: false,
            ask_programs: false,
            last_dir: String::new(),
            addons_off: Vec::new(),
            downloader: String::new(),
            backup_file: String::new(),
            zoom: HashMap::new(),
        }
    }
}

impl Settings {
    /// Minutes before an unused tab sleeps, and how many tabs may stay awake.
    pub fn sleep_policy(&self) -> Option<(u64, usize)> {
        match self.memory.as_str() {
            "off" => None,
            "max" => Some((1, 2)),
            _ => Some((5, 5)),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub visits: u32,
    pub last: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
}

/// The second name of a file that the engine holds back, until the user answers.
pub fn aside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".ingun-part");
    name.into()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: u64,
    pub url: String,
    pub path: PathBuf,
    /// active, done, failed, stopped or given (to IngUn Downloader)
    pub state: String,
    pub time: u64,
    #[serde(skip)]
    pub private: bool,
    /// The page it was started from. Only while the app runs.
    #[serde(skip)]
    pub page: String,
    /// What IngUn Antivirus said, see `antivirus::check`. "checking" while it looks.
    #[serde(default)]
    pub verdict: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SavedWindow {
    pub tabs: Vec<SavedTab>,
    pub active: usize,
}

impl SavedWindow {
    /// Adds addresses as tabs, in front of the ones that are there. They take the place of a start page.
    pub fn show(&mut self, urls: impl Iterator<Item = String>) {
        for url in urls {
            let tab = SavedTab { url, ..SavedTab::default() };
            match self.tabs.get_mut(self.active) {
                Some(now) if now.url == crate::app::HOME && !now.pinned => *now = tab,
                _ => {
                    self.tabs.push(tab);
                    self.active = self.tabs.len() - 1;
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum File {
    Settings = 1,
    History = 2,
    Bookmarks = 4,
    Downloads = 8,
    Session = 16,
}

pub struct Store {
    dir: PathBuf,
    dirty: u8,
    pub settings: Settings,
    pub history: Vec<Visit>,
    pub bookmarks: Vec<Bookmark>,
    pub downloads: Vec<Download>,
    pub session: Vec<SavedWindow>,
}

fn load<T: DeserializeOwned + Default>(dir: &Path, name: &str) -> T {
    let path = dir.join(name);
    let Ok(text) = fs::read(&path) else { return T::default() };
    serde_json::from_slice(&text).unwrap_or_else(|e| {
        // Keep the unreadable file so nothing is lost when the next save replaces it.
        eprintln!("{name} is damaged ({e}); starting fresh");
        let _ = fs::rename(&path, dir.join(format!("{name}.damaged")));
        T::default()
    })
}

fn save<T: Serialize>(dir: &Path, name: &str, value: &T) -> io::Result<()> {
    let temp = dir.join(format!("{name}.tmp"));
    fs::write(&temp, serde_json::to_vec(value)?)?;
    fs::rename(temp, dir.join(name))
}

impl Store {
    pub fn open(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let mut downloads: Vec<Download> = load(&dir, "downloads.json");
        for d in downloads.iter_mut().filter(|d| d.verdict == "checking") {
            d.verdict.clear();
        }
        for d in downloads.iter_mut().filter(|d| d.state == "active") {
            let _ = fs::remove_file(aside(&d.path));
            d.state = "failed".into();
        }
        Self {
            settings: load(&dir, "settings.json"),
            history: load(&dir, "history.json"),
            bookmarks: load(&dir, "bookmarks.json"),
            session: load(&dir, "session.json"),
            downloads,
            dir,
            dirty: 0,
        }
    }

    pub fn touch(&mut self, file: File) {
        self.dirty |= file as u8;
    }

    pub fn flush(&mut self) {
        let dirty = std::mem::take(&mut self.dirty);
        let mut write = |file: File, result: &dyn Fn(&Path) -> io::Result<()>| {
            if dirty & file as u8 != 0
                && let Err(e) = result(&self.dir)
            {
                eprintln!("could not save browser data: {e}");
                self.dirty |= file as u8;
            }
        };
        write(File::Settings, &|d| save(d, "settings.json", &self.settings));
        write(File::History, &|d| save(d, "history.json", &self.history));
        write(File::Bookmarks, &|d| save(d, "bookmarks.json", &self.bookmarks));
        write(File::Session, &|d| save(d, "session.json", &self.session));
        write(File::Downloads, &|d| {
            save(d, "downloads.json", &self.downloads.iter().filter(|d| !d.private).collect::<Vec<_>>())
        });
    }

    /// History is ordered from oldest to newest visit, with one entry per URL.
    pub fn visit(&mut self, url: &str, title: &str) {
        let visits = match self.history.iter().rposition(|v| v.url == url) {
            Some(i) => self.history.remove(i).visits + 1,
            None => 1,
        };
        self.history.push(Visit { url: url.into(), title: title.into(), visits, last: now() });
        if self.history.len() > HISTORY_LIMIT {
            self.history.drain(..self.history.len() - HISTORY_LIMIT);
        }
        self.touch(File::History);
    }

    /// Merges the history of another browser.
    pub fn add_history(&mut self, found: Vec<Visit>) {
        let mut all: HashMap<String, Visit> = found.into_iter().map(|v| (v.url.clone(), v)).collect();
        for own in self.history.drain(..) {
            match all.get_mut(&own.url) {
                Some(v) if v.last > own.last => v.visits = v.visits.max(own.visits),
                _ => drop(all.insert(own.url.clone(), own)),
            }
        }
        self.history = all.into_values().collect();
        self.history.sort_by_key(|v| v.last);
        self.history.drain(..self.history.len().saturating_sub(HISTORY_LIMIT));
        self.touch(File::History);
    }

    pub fn retitle(&mut self, url: &str, title: &str) {
        if let Some(v) = self.history.iter_mut().rev().take(50).find(|v| v.url == url)
            && v.title != title
        {
            v.title = title.into();
            self.touch(File::History);
        }
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn add_download(&mut self, download: Download) {
        self.downloads.push(download);
        if self.downloads.len() > DOWNLOAD_LIMIT {
            self.downloads.remove(0);
        }
        self.touch(File::Downloads);
    }

    /// Best matches for the address bar as (kind, url, title).
    pub fn suggest(&self, query: &str, limit: usize) -> Vec<(&'static str, String, String)> {
        let words: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_owned).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let score = |url: &str, title: &str, visits: u32, bonus: i64| {
            let bare = url.split_once("://").map_or(url, |(_, rest)| rest).trim_start_matches("www.").to_lowercase();
            let title = title.to_lowercase();
            words.iter().all(|w| bare.contains(w) || title.contains(w)).then(|| {
                let prefix = if bare.starts_with(&words[0]) { 1000 } else { 0 };
                prefix + bonus + 20 * i64::from(visits.min(40)) - (bare.len() as i64).min(200)
            })
        };
        let mut found: Vec<(i64, &'static str, &str, &str)> = Vec::new();
        for b in &self.bookmarks {
            if let Some(s) = score(&b.url, &b.title, 5, 300) {
                found.push((s, "bookmark", &b.url, &b.title));
            }
        }
        for v in &self.history {
            if !self.is_bookmarked(&v.url)
                && let Some(s) = score(&v.url, &v.title, v.visits, 0)
            {
                found.push((s, "history", &v.url, &v.title));
            }
        }
        found.sort_by_key(|f| std::cmp::Reverse(f.0));
        found.into_iter().take(limit).map(|(_, kind, url, title)| (kind, url.into(), title.into())).collect()
    }

    /// The most visited sites, one per host, for the start page.
    pub fn top_sites(&self, limit: usize) -> Vec<(String, String)> {
        let mut by_host: HashMap<String, (&Visit, u32)> = HashMap::new();
        for v in &self.history {
            let Some(host) = crate::address::host(&v.url) else { continue };
            let entry = by_host.entry(host).or_insert((v, 0));
            entry.1 += v.visits;
            if v.url.len() < entry.0.url.len() {
                entry.0 = v;
            }
        }
        let mut sites: Vec<_> = by_host.into_iter().collect();
        sites.sort_by(|a, b| b.1.1.cmp(&a.1.1).then(a.0.cmp(&b.0)));
        sites.into_iter().take(limit).map(|(host, (v, _))| (v.url.clone(), host)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ingun-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn history_round_trip_and_suggestions() {
        let dir = temp("history");
        let mut s = Store::open(dir.clone());
        s.visit("https://news.example/", "ข่าววันนี้");
        s.visit("https://rust-lang.org/", "Rust");
        s.visit("https://rust-lang.org/", "Rust");
        s.flush();
        let s = Store::open(dir);
        assert_eq!(s.history.len(), 2);
        assert_eq!(s.history[1].visits, 2);
        assert_eq!(s.suggest("rust", 5)[0].1, "https://rust-lang.org/");
        assert_eq!(s.suggest("ข่าว", 5)[0].1, "https://news.example/");
        assert!(s.suggest("nothing", 5).is_empty());
        assert_eq!(s.top_sites(1)[0].1, "rust-lang.org");
    }

    #[test]
    fn damaged_file_is_kept() {
        let dir = temp("damaged");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bookmarks.json"), "{oops").unwrap();
        assert!(Store::open(dir.clone()).bookmarks.is_empty());
        assert!(dir.join("bookmarks.json.damaged").exists());
    }

    #[test]
    fn private_downloads_are_not_saved() {
        let dir = temp("downloads");
        let mut s = Store::open(dir.clone());
        for private in [true, false] {
            s.add_download(Download { id: 1, url: String::new(), path: "x".into(), state: "done".into(), time: 0, private, page: String::new(), verdict: String::new() });
        }
        s.flush();
        assert_eq!(Store::open(dir).downloads.len(), 1);
    }
}
