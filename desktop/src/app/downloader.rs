//! IngUn Downloader: asking whether it may take over downloads, handing them to it and offering the videos in a page.

use super::{App, Tab, now, platform};
use crate::{Msg, TabId, WinId, addons, handoff::{self, Messenger, Outcome}, menu, running::{self, Answer}, store::File, view};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, time::Duration};
use wry::WebView;

/// How many videos of a page are remembered.
const MOST_MEDIA: usize = 30;

/// A job that the app has yet to answer.
pub struct Handing {
    job: Value,
    /// None until the cookies are there.
    messenger: Option<Messenger>,
    /// Lets the engine go on with the download, or tells it that it is not wanted.
    held: Option<Answer>,
    /// A video that the user picked, which is not one of the engine's downloads.
    media: Option<WinId>,
}

impl Handing {
    pub(super) fn take_held(&mut self) -> Option<Answer> {
        self.held.take()
    }

    /// Whether the engine waits for the answer.
    pub(super) fn is_held(&self) -> bool {
        self.held.is_some()
    }
}

impl Drop for Handing {
    fn drop(&mut self) {
        // WebKit ends the program when it never hears where a download goes.
        if let Some(answer) = self.held.take() {
            answer(None);
        }
    }
}

/// What this browser knows of IngUn Downloader.
#[derive(Default)]
pub struct Downloader {
    app: Option<PathBuf>,
    /// The question whether it may take over is open, perhaps because of this download.
    asks: bool,
    asked_for: Option<u64>,
    /// From the app, so that it does not ask about every file. Kept apart from the settings, which go into backups.
    token: String,
    token_file: PathBuf,
    /// Tells the app about the setting.
    report: Option<Messenger>,
}

impl Downloader {
    pub fn new(dir: &Path) -> Self {
        let token_file = dir.join("downloader-token");
        Self { token: std::fs::read_to_string(&token_file).unwrap_or_default(), token_file, ..Self::default() }
    }
}

/// A video or music in a page.
pub struct Media {
    url: String,
    /// Of the page or the frame that plays it.
    page: String,
}

impl Tab {
    pub(super) fn found_media(&mut self, url: &str, page: &str) -> bool {
        // A playlist often leads to others in folders below it, for each quality. The first one has them all.
        let below = |m: &Media| {
            let folder = m.url.split(['?', '#']).next().and_then(|u| u.rsplit_once('/')).map(|(f, _)| f);
            view::is_playlist(&m.url, "") && folder.is_some_and(|f| url.strip_prefix(f).is_some_and(|rest| rest.split(['?', '#']).next().is_some_and(|r| r.matches('/').count() > 1)))
        };
        if !crate::address::is_web(url) || self.media.len() >= MOST_MEDIA || self.media.iter().any(|m| m.url == url || below(m)) {
            return false;
        }
        self.media.push(Media { url: url.into(), page: page.into() });
        true
    }

    /// The videos to offer: none when the page plays protected ones, which nobody can save.
    fn media_list(&self) -> Vec<(&str, &str)> {
        if self.protected || self.view.is_none() {
            return Vec::new();
        }
        let own = (addons::is_media(&self.url) && self.media.iter().all(|m| m.url != self.url)).then_some((self.url.as_str(), ""));
        own.into_iter().chain(self.media.iter().map(|m| (m.url.as_str(), m.page.as_str()))).collect()
    }
}

impl App {
    /// Looks for the app again. It may have been installed or removed.
    pub(super) fn find_downloader(&mut self) {
        let found = addons::downloader();
        if found != self.downloader.app {
            self.downloader.app = found;
            self.changed = true;
        }
        platform::watch_media(self.offers_downloader());
    }

    /// Whether the user can hand something over by hand.
    pub(super) fn offers_downloader(&self) -> bool {
        self.downloader.app.is_some() && self.store.settings.downloader != "no"
    }

    /// Whether the engine has to wait with each download until the app has answered.
    pub(super) fn holds_downloads(&self) -> bool {
        self.store.settings.ask_where || self.store.settings.downloader == "always"
    }

    // ---- The question ----

    /// The app wants to become the default. That only makes the browser ask.
    pub(super) fn look_for_wish(&mut self) {
        if handoff::is_wished(now()) {
            self.find_downloader();
            if self.store.settings.downloader == "always" { self.report_downloader() } else { self.ask_downloader(None) }
        }
    }

    pub(super) fn ask_downloader(&mut self, download: Option<u64>) {
        if self.downloader.app.is_none() {
            return;
        }
        self.downloader.asks = true;
        self.downloader.asked_for = download;
        self.show_question(self.focused);
    }

    pub(super) fn show_question(&self, win: WinId) {
        if let Some(w) = self.win(win).filter(|_| self.downloader.asks) {
            w.send(&json!({"type": "ask", "kind": "downloader"}));
        }
    }

    pub(super) fn downloader_command(&mut self, command: &Value) {
        let wanted = command["do"].as_str().unwrap_or_default();
        if !matches!(wanted, "always" | "choose" | "no") {
            return;
        }
        self.store.settings.downloader = wanted.into();
        self.downloader.asks = false;
        let download = self.downloader.asked_for.take();
        self.settings_changed();
        self.store.flush();
        self.find_downloader();
        self.changed = true;
        for w in &self.wins {
            w.send(&json!({"type": "answered"}));
        }
        self.report_downloader();
        // The download that raised the question has begun in the meantime. If it is over, nobody has to get it again.
        if let Some(id) = download.filter(|id| wanted == "always" && self.active_downloads.contains_key(id)) {
            self.hand_over(id, None);
        }
    }

    fn report_downloader(&mut self) {
        let Some(app) = &self.downloader.app else { return };
        let job = json!({"v": 1, "kind": "state", "default": self.store.settings.downloader == "always"});
        self.downloader.report = handoff::give(app, &job, |_| ());
    }

    // ---- Downloads ----

    /// Whether a new download goes to the app by itself. Private windows keep theirs, and what a form got cannot be asked for
    /// again.
    pub(super) fn takes_over(&self, id: u64, url: &str, private: bool) -> bool {
        self.store.settings.downloader == "always" && self.downloader.app.is_some() && !private && Self::can_hand(id, url)
    }

    pub(super) fn can_hand(id: u64, url: &str) -> bool {
        crate::address::is_web(url) && running::facts(id).is_none_or(|(_, asked)| !asked.posted)
    }

    /// Asks the app to take a download. The engine waits if it is held; otherwise it goes on until the app has the file.
    pub(super) fn hand_over(&mut self, id: u64, held: Option<Answer>) {
        let Some(download) = self.store.downloads.iter().find(|d| d.id == id) else { return };
        let (url, page, private) = (download.url.clone(), download.page.clone(), download.private);
        let name = download.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (kind, asked) = running::facts(id).unwrap_or_default();
        let referrer = if asked.referrer.is_empty() { handoff::referrer(&page, &url) } else { asked.referrer };
        let tab = self.active_downloads.get(&id).copied();
        let title = self.wins.iter().flat_map(|w| &w.tabs).find(|t| t.url == page).map(|t| t.title.clone()).unwrap_or_default();
        let job = json!({
            "v": 1, "kind": "file", "url": url, "name": name, "size": running::bytes(id).map_or(0, |(_, all)| all), "mime": kind,
            "referrer": referrer, "page": page, "title": title, "private": private,
        });
        self.send_job(id, tab, private, Handing { job, messenger: None, held, media: None });
    }

    fn send_job(&mut self, id: u64, tab: Option<TabId>, private: bool, mut handing: Handing) {
        let url = handing.job["url"].as_str().unwrap_or_default().to_owned();
        let proxy = self.proxy.clone();
        let view = self.view_with_cookies(tab, private);
        let agent = view.map(|v| platform::identity(v, &url, move |cookies| drop(proxy.send_event(Msg::JobCookies(id, cookies)))));
        // An engine that does not answer must not keep the download waiting.
        self.later(Duration::from_secs(if agent.is_some() { 3 } else { 0 }), Msg::JobCookies(id, String::new()));
        handing.job["userAgent"] = agent.unwrap_or_default().into();
        self.handing.insert(id, handing);
        self.changed = true;
        self.refresh("downloads");
    }

    /// Any page of the same kind of window has the same cookies. Private tabs of macOS do not share theirs.
    fn view_with_cookies(&self, tab: Option<TabId>, private: bool) -> Option<&WebView> {
        let own = self.wins.iter().flat_map(|w| &w.tabs).find(|t| Some(t.id) == tab).and_then(|t| t.view.as_ref());
        let parked = || self.parked.iter().find(|(id, _)| Some(*id) == tab).map(|(_, v)| v);
        let others = || self.wins.iter().filter(|w| w.host.private == private && !private).flat_map(|w| &w.tabs).find_map(|t| t.view.as_ref());
        own.or_else(parked).or_else(others)
    }

    pub(super) fn job_cookies(&mut self, id: u64, cookies: String) {
        let Some(handing) = self.handing.get_mut(&id).filter(|h| h.messenger.is_none()) else { return };
        let mut job = std::mem::take(&mut handing.job);
        job["cookie"] = cookies.into();
        job["token"] = self.downloader.token.clone().into();
        let proxy = self.proxy.clone();
        let done = move |outcome| drop(proxy.send_event(Msg::JobDone(id, outcome)));
        handing.messenger = self.downloader.app.as_ref().and_then(|app| handoff::give(app, &job, done));
        if handing.messenger.is_none() {
            self.job_done(id, Outcome::Browser);
        }
    }

    pub(super) fn job_done(&mut self, id: u64, outcome: Outcome) {
        // Without an entry the user stopped the download, or it was over before the answer.
        let Some(mut handing) = self.handing.remove(&id) else { return };
        if let Outcome::Accepted(Some(token)) = &outcome {
            self.downloader.token.clone_from(token);
            if let Err(e) = crate::single::write_private(&self.downloader.token_file, token) {
                eprintln!("could not keep the permission: {e}");
            }
        }
        if let Some(win) = handing.media {
            if let Some(w) = self.win(win).filter(|_| outcome == Outcome::Browser) {
                let text = if self.thai() { "IngUn Downloader ไม่ได้รับวิดีโอนี้ ลองอีกครั้ง" } else { "IngUn Downloader did not take this video. Try again" };
                w.send(&json!({"type": "ask", "kind": "note", "text": text, "bad": true}));
            }
            return;
        }
        let held = handing.take_held();
        match outcome {
            Outcome::Browser => match held {
                Some(answer) => self.keep_here(id, answer),
                None => {
                    self.changed = true;
                    self.refresh("downloads");
                }
            },
            Outcome::Accepted(_) => self.leave(id, held, "given"),
            Outcome::Cancelled => self.leave(id, held, "stopped"),
        }
    }

    /// The engine goes on with a download that it held back.
    fn keep_here(&mut self, id: u64, answer: Answer) {
        let Some(download) = self.store.downloads.iter().find(|d| d.id == id) else { return answer(None) };
        let (url, path) = (download.url.clone(), download.path.clone());
        let tab = self.active_downloads.get(&id).copied().unwrap_or_default();
        let Some(place) = self.final_place(tab, &path) else { return self.leave(id, Some(answer), "stopped") };
        answer(Some(&place));
        running::place(id, &place);
        if let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) {
            download.path = place;
        }
        // A question of the system may have kept the time.
        self.looks.remove(&id);
        self.stopped.retain(|(u, _)| *u != url);
        self.changed = true;
        self.refresh("downloads");
    }

    /// Ends the engine's part in a download.
    pub(super) fn leave(&mut self, id: u64, held: Option<Answer>, state: &str) {
        let Some(download) = self.store.downloads.iter().find(|d| d.id == id) else { return };
        let (url, path) = (download.url.clone(), download.path.clone());
        if !self.active_downloads.contains_key(&id) {
            // It had failed or was stopped before the user handed it over.
            if state == "given" && let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) {
                download.state = state.into();
                self.store.touch(File::Downloads);
            }
            self.changed = true;
            return self.refresh("downloads");
        }
        self.stopped.push((url, std::time::Instant::now()));
        match held {
            // It has no file yet, and its name may be that of another one.
            Some(answer) => answer(None),
            None => {
                running::stop(id);
                // The name was free when the download began, so this can only be the unfinished file.
                let _ = std::fs::remove_file(crate::store::aside(&path));
                let _ = std::fs::remove_file(path);
            }
        }
        self.finish(id, state);
    }

    // ---- Videos ----

    /// What the script in a page noticed. Pages can say anything here, so it only adds addresses to a list for the user.
    pub(super) fn media_message(&mut self, id: TabId, page: &str, body: &str) {
        let Ok(message) = serde_json::from_str::<Value>(body) else { return };
        let Some(tab) = self.tab_mut(id) else { return };
        // WebKitGTK names the page for messages from its frames too, so the script says where it is.
        let page = message["page"].as_str().unwrap_or(page);
        if message["locked"] == json!(true) {
            tab.protected = true;
        } else if !tab.found_media(message["url"].as_str().unwrap_or_default(), page) {
            return;
        }
        self.changed = true;
    }

    pub(super) fn media_count(&self, tab: &Tab) -> usize {
        if self.offers_downloader() { tab.media_list().len() } else { 0 }
    }

    pub(super) fn media_menu(&self, win: WinId) {
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(w.active) else { return };
        let names: Vec<_> = tab.media_list().into_iter().map(|(url, _)| (media_name(url), url)).collect();
        if !names.is_empty() {
            platform::show_menu(&w.host.window, &menu::media(self.thai(), tab.id, &names));
        }
    }

    /// The user picked a video, which is also the permission for this one.
    pub(super) fn get_media(&mut self, win: WinId, id: TabId, url: &str) {
        if !self.offers_downloader() {
            return;
        }
        let Some(w) = self.win(win) else { return };
        let private = w.host.private;
        let Some(tab) = w.tab(id) else { return };
        let Some((_, frame)) = tab.media_list().into_iter().find(|(u, _)| *u == url) else { return };
        let job = json!({
            "v": 1, "kind": "media", "url": url, "name": "", "size": 0, "mime": "", "referrer": handoff::referrer(frame, url),
            "page": tab.url, "title": tab.title, "private": private,
        });
        self.send_job(view::new_download_id(), Some(id), private, Handing { job, messenger: None, held: None, media: Some(win) });
    }
}

/// The last parts of an address, which tell videos of the same page apart.
fn media_name(url: &str) -> String {
    let Ok(url) = url::Url::parse(url) else { return String::new() };
    let host = url.host_str().unwrap_or_default().trim_start_matches("www.").to_owned();
    let file = url.path_segments().and_then(|mut s| s.next_back()).map(view::decode).unwrap_or_default();
    let count = file.chars().count();
    let file = if count > 48 { file.chars().take(28).chain(['…']).chain(file.chars().skip(count - 18)).collect() } else { file };
    if file.is_empty() { host } else { format!("{file} · {host}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_each_video_once() {
        let mut tab = Tab::new(1, "https://a.example/watch");
        assert!(tab.found_media("https://cdn.example/v/master.m3u8?t=1", "https://a.example/watch"));
        assert!(!tab.found_media("https://cdn.example/v/master.m3u8?t=1", ""));
        assert!(!tab.found_media("https://cdn.example/v/720/index.m3u8", ""), "a quality of the first one");
        assert!(tab.found_media("https://cdn.example/v/other.m3u8?next=/a/b", ""));
        assert!(tab.found_media("https://cdn.example/clip.mp4", ""));
        assert!(!tab.found_media("blob:https://a.example/1", ""));
        assert!(!tab.found_media("file:///etc/passwd", ""));
        assert_eq!(tab.media.len(), 3);
    }

    #[test]
    fn names_are_short() {
        assert_eq!(media_name("https://www.cdn.example/a/%E0%B9%81%E0%B8%A1%E0%B8%A7.mp4?x=1"), "แมว.mp4 · cdn.example");
        assert_eq!(media_name("https://cdn.example/"), "cdn.example");
        assert!(media_name(&format!("https://cdn.example/{}.mp4", "a".repeat(300))).chars().count() < 65);
    }
}
