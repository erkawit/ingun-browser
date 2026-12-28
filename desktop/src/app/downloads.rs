//! The list of downloads and how far the running ones are.

use super::{App, HOME, Win, downloader::Handing, now, platform};
use crate::{Msg, TabId, WinId, addons, antivirus, running::{self, Look}, store::{Download, File, aside}, view};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

/// How often the interface hears about running downloads. Nothing runs while there are none.
const STEP: Duration = Duration::from_millis(300);
/// How many files the menu under the button shows.
const RECENT: usize = 5;

/// Kinds of files that the engine holds back until the user agrees to keep them, unless SmartScreen knows them. It lets
/// documents, archives, scripts and disk images through.
const PROGRAMS: &[&str] = &["exe", "msi", "msp", "mst", "com", "scr", "pif", "cpl", "dll", "ocx", "sys"];

fn is_program(path: &Path) -> bool {
    path.extension().is_some_and(|e| PROGRAMS.contains(&e.to_string_lossy().to_lowercase().as_str()))
}

impl App {
    pub(super) fn download_started(&mut self, tab: TabId, id: u64, url: String, path: PathBuf) {
        if running::is_again(&url) {
            return;
        }
        running::claim(id, &url);
        let filled = platform::take_filled(&url);
        if let Some(path) = platform::take_pdf(&url) {
            running::forget(id);
            if let Some(t) = self.tab_mut(tab) {
                t.loading = true;
            }
            self.pdfs.insert(path, (url, tab));
            self.changed = true;
            return;
        }
        let mut path = path;
        let mut wanted = true;
        let mut held = running::waiting(&url);
        let private = self.is_private(tab);
        let handed = self.takes_over(id, &url, private);
        if !handed && let Some(answer) = held.take() {
            let place = self.final_place(tab, &path);
            if place.is_none() {
                self.stopped.push((url.clone(), Instant::now()));
            }
            answer(place.as_deref());
            wanted = place.is_some();
            path = place.unwrap_or(path);
        }
        if wanted {
            self.active_downloads.insert(id, tab);
            self.progress.insert(id, (0, 0));
            running::place(id, &path);
            self.store.add_download(Download { id, url: url.clone(), path, state: "active".into(), time: now(), private, page: self.page_of(tab, &url), verdict: String::new() });
        } else {
            running::forget(id);
        }
        // Without this, a link that another app opened seems to close its tab for no reason.
        if let (true, Some(w)) = (wanted, self.owner(tab).or(Some(self.focused)).and_then(|w| self.win_mut(w))) {
            w.started = true;
        }
        let mut empty = false;
        if let Some(t) = self.tab_mut(tab) {
            t.loading = false;
            empty = filled || t.title.is_empty() && !t.can_go_back();
        }
        // A link that only started a download leaves an empty new tab behind.
        if empty && let Some(win) = self.owner(tab) {
            if self.win(win).is_some_and(|w| w.tabs.len() == 1) {
                self.add_tab(win, HOME, None, true);
            }
            self.close_tab(win, tab);
            if let Some(w) = self.win_mut(win) {
                w.closed.pop();
            }
        }
        self.changed = true;
        self.refresh("downloads");
        if handed {
            self.hand_over(id, held);
        } else if wanted && !private && self.store.settings.downloader.is_empty() && Self::can_hand(id, &url) {
            self.find_downloader();
            self.ask_downloader(Some(id));
        }
    }

    /// The page that a download was started from. A new tab for the file itself shows nothing, so there it is the page
    /// that opened the tab. A link from another app comes from no page.
    fn page_of(&self, tab: TabId, url: &str) -> String {
        let Some(w) = self.wins.iter().find(|w| w.tab(tab).is_some()) else { return String::new() };
        let own = &w.tabs[w.index(tab)];
        let blank = own.title.is_empty() && !own.can_go_back();
        let page = if blank { own.opener.and_then(|o| w.tab(o)) } else { Some(own).filter(|t| t.url != url) };
        page.map(|t| t.url.clone()).filter(|u| crate::address::is_web(u)).unwrap_or_default()
    }

    /// Where a download that the engine holds back goes, or nothing when the user does not want it.
    pub(super) fn final_place(&mut self, tab: TabId, path: &Path) -> Option<PathBuf> {
        if self.store.settings.ask_where {
            return self.ask_place(tab, path);
        }
        Some(view::free_path(path.parent()?, &path.file_name()?.to_string_lossy()))
    }

    /// Lets the user choose the place of a file, starting in the folder of the last one. The download folder stays.
    fn ask_place(&mut self, tab: TabId, path: &Path) -> Option<PathBuf> {
        let last = PathBuf::from(&self.store.settings.last_dir);
        let folder = if last.is_dir() { last } else { view::download_dir(&self.store.settings) };
        let free = view::free_path(&folder, &path.file_name()?.to_string_lossy());
        let name = free.file_name()?.to_string_lossy();
        let host = self.owner(tab).or(Some(self.focused)).and_then(|w| self.win(w))?.host.clone();
        #[cfg(feature = "testing")]
        let place = if self.picks.is_empty() { Some(folder.join(&*name)) } else { self.picks.remove(0) };
        #[cfg(not(feature = "testing"))]
        let place = platform::pick_place(&host.window, &folder, &name);
        drop(host);
        let place = place?;
        // The user agreed to replace it, and WebKit does not write over a file.
        if place.is_file() && let Err(e) = std::fs::remove_file(&place) {
            eprintln!("could not replace the file: {e}");
        }
        if let Some(folder) = place.parent().map(|p| p.to_string_lossy().into_owned()).filter(|f| *f != self.store.settings.last_dir) {
            self.store.settings.last_dir = folder;
            self.store.touch(File::Settings);
        }
        Some(place)
    }

    pub(super) fn download_ended(&mut self, url: &str, path: Option<PathBuf>, ok: bool) {
        let shown = self.pdfs.iter().find(|(p, (u, _))| path.as_ref() == Some(p) || path.is_none() && u == url).map(|(p, _)| p.clone());
        if let Some((file, (url, tab))) = shown.and_then(|p| self.pdfs.remove_entry(&p)) {
            if let Some(tab) = self.tab_mut(tab) {
                tab.loading = false;
            }
            if ok { self.pdf_arrived(tab, &url, file) } else { self.fail(tab, "error") }
            return;
        }
        self.stopped.retain(|(_, at)| at.elapsed() < Duration::from_secs(5));
        if let (false, Some(at)) = (ok, self.stopped.iter().position(|(u, _)| u == url)) {
            self.stopped.remove(at);
            return;
        }
        // One that waits for IngUn Downloader cannot be complete, even if it has the same address.
        let waits = |id| ok && self.handing.get(&id).is_some_and(Handing::is_held);
        let running = |d: &&mut Download| d.state == "active" && !waits(d.id) && (path.as_ref() == Some(&d.path) || d.url == url);
        if let Some(download) = self.store.downloads.iter_mut().find(running) {
            if let Some(path) = path.clone() {
                download.path = path;
            }
            let id = download.id;
            self.finish(id, if ok { "done" } else { "failed" });
        }
    }

    pub(super) fn finish(&mut self, id: u64, state: &str) {
        // This takes back a question that is still open in IngUn Downloader.
        self.handing.remove(&id);
        running::forget(id);
        self.active_downloads.remove(&id);
        self.progress.remove(&id);
        self.looks.remove(&id);
        self.held.remove(&id);
        if let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) {
            download.state = state.into();
            let private = download.private;
            for win in self.wins.iter_mut().filter(|w| w.host.private || !private) {
                if !matches!(state, "stopped" | "given") && !win.shelf {
                    win.news = if state == "done" { "done" } else { "failed" };
                }
            }
        }
        self.trying.remove(&id);
        if state == "done" && self.store.downloads.iter().any(|d| d.id == id && d.verdict.is_empty()) {
            self.check_download(id);
        }
        self.store.touch(File::Downloads);
        let active = &self.active_downloads;
        self.parked.retain(|(tab, _)| active.values().any(|t| t == tab));
        self.orphans.retain(|tab| active.values().any(|t| t == tab));
        self.changed = true;
        self.refresh("downloads");
    }

    /// Has IngUn Antivirus look at a new file, if it is there.
    fn check_download(&mut self, id: u64) {
        if !antivirus::is_ready() {
            return;
        }
        let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) else { return };
        download.verdict = "checking".into();
        let (path, proxy) = (download.path.clone(), self.proxy.clone());
        std::thread::spawn(move || drop(proxy.send_event(Msg::Checked(id, antivirus::check(&path)))));
    }

    pub(super) fn download_checked(&mut self, id: u64, verdict: String) {
        let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) else { return };
        let (bad, private) = (!matches!(verdict.as_str(), "" | "clean"), download.private);
        download.verdict = verdict.clone();
        // A file that Windows holds back, see `hold`.
        if self.active_downloads.contains_key(&id) {
            self.trying.remove(&id);
            match verdict.split(' ').next() {
                Some("clean") => self.keep(id),
                Some("taken") => {
                    self.stopped.push((download.url.clone(), Instant::now()));
                    running::stop(id);
                    self.finish(id, "done");
                }
                _ => self.ask_to_keep(id),
            }
        }
        for win in self.wins.iter_mut().filter(|w| bad && !w.shelf && (w.host.private || !private)) {
            win.news = "failed";
        }
        self.store.touch(File::Downloads);
        self.changed = true;
        self.refresh("downloads");
    }

    /// Ends the wait of the event loop: for the regular work, for running downloads or for both.
    pub fn wake_up(&mut self) {
        if !self.progress.is_empty() && self.last_step.elapsed() >= STEP {
            self.last_step = Instant::now();
            let mut moved = false;
            for (id, known) in &mut self.progress {
                if let Some(bytes) = running::bytes(*id).filter(|b| b != known) {
                    *known = bytes;
                    moved = true;
                }
            }
            self.look_at_files();
            if moved {
                self.wins.iter().for_each(|w| self.send_progress(w));
            }
        }
        if self.last_tick.elapsed() >= Self::tick_length() {
            self.tick();
        }
    }

    /// Finds the downloads that the engine will not end by itself: those of tabs that it closed, and files that
    /// SmartScreen does not know or takes for dangerous. The engine waits for an answer about those without a word.
    fn look_at_files(&mut self) {
        let mut over = Vec::new();
        for (id, tab) in &self.active_downloads {
            let alone = self.orphans.contains(tab);
            let look = running::file(*id, alone);
            let (last, since) = self.looks.entry(*id).or_insert((look, Instant::now()));
            if *last != look {
                (*last, *since) = (look, Instant::now());
            }
            let (next, wait) = match look {
                Look::Whole if alone => (Self::arrived as fn(&mut Self, u64), 700),
                Look::Broken if alone => (Self::fail_download as _, 20_000),
                // A virus scanner may take a moment too. If it was only that, the end of the download takes the question back.
                Look::Whole => (Self::hold as _, 5000),
                _ => continue,
            };
            if since.elapsed() >= Duration::from_millis(wait) && !self.held.contains(id) && !self.trying.contains(id) && !self.handing.contains_key(id) {
                over.push((*id, next));
            }
        }
        for (id, next) in over {
            next(self, id);
        }
    }

    fn fail_download(&mut self, id: u64) {
        self.finish(id, "failed");
    }

    /// The file of a tab that the engine closed is there. The engine does not tell whether it holds the file back, so
    /// the user is asked about every kind that it may hold back.
    fn arrived(&mut self, id: u64) {
        let Some(path) = self.store.downloads.iter().find(|d| d.id == id).map(|d| d.path.clone()) else { return };
        if !is_program(&path) {
            return self.finish(id, "done");
        }
        running::avoid(path);
        self.hold(id);
    }

    /// Decides about a file that Windows holds back. IngUn Antivirus answers for the user, unless they want to do it.
    fn hold(&mut self, id: u64) {
        if self.store.settings.ask_programs || !antivirus::is_ready() {
            return self.ask_to_keep(id);
        }
        self.trying.insert(id);
        self.check_download(id);
        self.refresh("downloads");
    }

    /// Asks the user whether to keep a file.
    fn ask_to_keep(&mut self, id: u64) {
        self.held.insert(id);
        let private = self.store.downloads.iter().any(|d| d.id == id && d.private);
        for win in self.wins.iter_mut().filter(|w| w.host.private || !private) {
            win.news = "failed";
        }
        let tab = self.active_downloads.get(&id).copied();
        if let Some(w) = tab.and_then(|t| self.owner(t)).or(Some(self.focused)).and_then(|w| self.win_mut(w)) {
            w.started = true;
        }
        self.changed = true;
        self.refresh("downloads");
    }

    /// Takes a file away from the engine, which would delete it. The mark that makes Windows check it when it is opened stays.
    fn keep(&mut self, id: u64) {
        let Some(download) = self.store.downloads.iter().find(|d| d.id == id) else { return };
        let (path, url) = (download.path.clone(), download.url.clone());
        if self.active_downloads.get(&id).is_some_and(|tab| self.orphans.contains(tab)) {
            // The engine no longer listens, and deletes what has this name when it ends. So the file gets another one.
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let kept = view::free_path(path.parent().unwrap_or(Path::new("")), &name);
            if let Err(e) = std::fs::rename(&path, &kept) {
                eprintln!("could not keep the file: {e}");
                return self.finish(id, "failed");
            }
            if let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) {
                download.path = kept;
            }
            return self.finish(id, "done");
        }
        if let Err(e) = std::fs::rename(&path, aside(&path)) {
            return eprintln!("could not keep the file: {e}");
        }
        self.held.remove(&id);
        self.trying.insert(id);
        self.stopped.push((url, Instant::now()));
        running::stop(id);
        self.refresh("downloads");
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            // The engine deletes the file it knows a moment after it hears that the download is not wanted.
            std::thread::sleep(Duration::from_millis(1200));
            let ok = !path.exists() && std::fs::rename(aside(&path), &path).is_ok();
            drop(proxy.send_event(Msg::Kept(id, ok)));
        });
    }

    pub(super) fn download_kept(&mut self, id: u64, ok: bool) {
        self.trying.remove(&id);
        if !self.active_downloads.contains_key(&id) {
            return;
        }
        self.finish(id, if ok { "done" } else { "failed" });
    }

    pub fn next_tick(&self) -> Instant {
        let tick = self.last_tick + Self::tick_length();
        if self.progress.is_empty() { tick } else { tick.min(self.last_step + STEP) }
    }

    fn visible<'a>(&'a self, win: &'a Win) -> impl Iterator<Item = &'a Download> {
        self.store.downloads.iter().rev().filter(|d| !d.private || win.host.private)
    }

    fn send_progress(&self, win: &Win) {
        let items: Vec<_> = self.visible(win).filter(|d| !self.held.contains(&d.id) && !self.waits(d.id)).filter_map(|d| self.progress.get(&d.id).map(|(got, all)| json!([d.id, got, all]))).collect();
        win.send(&json!({"type": "progress", "items": items}));
    }

    /// Whether nothing happens until IngUn Downloader has answered.
    fn waits(&self, id: u64) -> bool {
        self.handing.contains_key(&id)
    }

    pub(super) fn running_downloads(&self, win: &Win) -> usize {
        self.visible(win).filter(|d| self.active_downloads.contains_key(&d.id) && !self.held.contains(&d.id) && !self.waits(d.id)).count()
    }

    pub(super) fn download_items(&self, win: &Win, most: usize) -> Value {
        let ready = addons::ready(&self.store.settings.addons_off);
        let hands = self.offers_downloader();
        let items = self.visible(win).take(most).map(|d| {
            let name = d.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
            let file = d.path.metadata();
            let (got, all) = self.progress.get(&d.id).copied().unwrap_or_default();
            json!({
                "id": d.id, "name": name, "url": d.url, "state": if self.held.contains(&d.id) { "held" } else if self.waits(d.id) { "asking" } else { &d.state }, "time": d.time, "verdict": d.verdict,
                "exists": file.is_ok(), "size": file.map(|f| f.len()).unwrap_or(0), "got": got, "all": all,
                "hand": hands && !self.waits(d.id) && matches!(d.state.as_str(), "active" | "failed" | "stopped") && !self.held.contains(&d.id) && Self::can_hand(d.id, &d.url),
                "tasks": if d.state == "done" { addons::tasks(&name, &ready) } else { Vec::new() },
            })
        });
        json!(items.collect::<Vec<_>>())
    }

    /// Fills the menu under the button of every window that has it open.
    pub(super) fn refresh_shelf(&self) {
        for win in self.wins.iter().filter(|w| w.shelf) {
            win.send(&json!({"type": "shelf", "items": self.download_items(win, RECENT)}));
        }
    }

    pub(super) fn download_command(&mut self, win: WinId, command: &Value) {
        let what = command["c"].as_str().unwrap_or_default();
        if what == "shelf" {
            // The place of the open menu, or nothing when it closed.
            let Some(w) = self.win_mut(win) else { return };
            w.shelf = command["open"] == json!(true);
            w.news = "";
            w.make_room(&command["place"], command["auto"] != json!(true));
            self.changed = true;
            if command["fill"] == json!(true) {
                self.refresh_shelf();
            }
            return;
        }
        let Some(download) = self.store.downloads.iter().find(|d| Some(d.id) == command["id"].as_u64()) else { return };
        let (id, path) = (download.id, download.path.clone());
        match what {
            // Not before the check is over, and not when it found something that is still there.
            "downloadOpen" if download.state == "done" && download.verdict != "checking" && !download.verdict.starts_with("threat") => platform::open_external(&path.to_string_lossy()),
            "downloadShow" => addons::reveal(&path, &self.store.settings.addons_off),
            // The app may have been removed since the list was drawn.
            "downloadGive" if download.state == "done" && !addons::run(command["do"].as_str().unwrap_or_default(), &path.to_string_lossy(), &self.store.settings.addons_off) => {
                self.refresh("downloads");
            }
            "downloadKeep" if self.held.contains(&id) => self.keep(id),
            "downloadHand" if self.offers_downloader() && !self.waits(id) && !self.held.contains(&id) && Self::can_hand(id, &download.url) => self.hand_over(id, None),
            "downloadStop" if self.waits(id) => {
                let held = self.handing.remove(&id).and_then(|mut h| h.take_held());
                self.leave(id, held, "stopped");
            }
            "downloadStop" if self.active_downloads.contains_key(&id) => {
                self.stopped.push((download.url.clone(), Instant::now()));
                running::stop(id);
                self.finish(id, "stopped");
                // The name was free when the download began, so this can only be the unfinished file.
                let _ = std::fs::remove_file(aside(&path));
                let _ = std::fs::remove_file(path);
            }
            "downloadRemove" => {
                self.handing.remove(&id);
                self.store.downloads.retain(|d| d.id != id);
                self.store.touch(File::Downloads);
                self.refresh("downloads");
            }
            _ => {}
        }
    }
}
