//! When to look for a new version, and what the interface shows about it.

use super::{App, Msg, platform};
use crate::{WinId, update::{self, Next, Release}};
use serde_json::{Value, json};
use std::{path::PathBuf, time::{Duration, Instant}};

/// Not while the first pages load.
const FIRST: Duration = Duration::from_secs(if cfg!(feature = "testing") { 0 } else { 8 });
const AGAIN: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Debug)]
pub enum News {
    /// The latest release, and the window whose user asked.
    Checked(Result<Release, String>, Option<WinId>),
    Bytes(u64),
    Loaded(Result<(), String>),
    Installed(Result<Next, String>),
}

pub struct Updates {
    folder: PathBuf,
    release: Option<Release>,
    /// "found", "loading", "ready", "installing" or "failed".
    step: &'static str,
    percent: u64,
    /// The user goes on without an urgent update that could not be loaded or installed.
    waived: bool,
    checking: bool,
    due: Instant,
    next: Next,
}

impl Updates {
    pub fn new(folder: PathBuf) -> Self {
        let release = update::waiting(&folder);
        let step = if release.is_some() { "ready" } else { "found" };
        Self { folder, release, step, percent: 0, waived: false, checking: false, due: Instant::now() + FIRST, next: None }
    }

    /// Nothing else can be done until the update is in place.
    pub fn is_blocking(&self) -> bool {
        !self.waived && self.release.as_ref().is_some_and(Release::is_urgent)
    }

    pub fn state(&self) -> Value {
        self.release.as_ref().map_or(Value::Null, |r| json!({"version": r.version, "step": self.step, "urgent": r.is_urgent(), "blocking": self.is_blocking()}))
    }

    /// Starts the new version, or whatever brings it in place.
    pub fn finish(&mut self) {
        update::stop();
        if let Some(mut next) = self.next.take()
            && let Err(e) = next.spawn()
        {
            eprintln!("could not start the new version: {e}");
        }
    }
}

impl App {
    /// An update that was loaded earlier asks again each time the app starts.
    pub(super) fn update_ready(&mut self) {
        if self.updates.step == "ready"
            && !self.asked
            && let Some(win) = self.wins.iter().find(|w| w.ready).map(|w| w.host.id)
        {
            self.asked = true;
            self.show_update(Some(win));
        }
    }

    pub(super) fn update_tick(&mut self) {
        if Instant::now() >= self.updates.due {
            self.look_for_update(None);
        }
    }

    fn look_for_update(&mut self, asker: Option<WinId>) {
        let updates = &mut self.updates;
        updates.due = Instant::now() + AGAIN;
        if updates.checking || !update::enabled() || matches!(updates.step, "loading" | "installing") {
            return;
        }
        updates.checking = true;
        let (folder, proxy) = (updates.folder.with_extension("check"), self.proxy.clone());
        std::thread::spawn(move || {
            let found = update::check(&folder).map_err(|e| e.to_string());
            update::clear(&folder);
            let _ = proxy.send_event(Msg::Update(News::Checked(found, asker)));
        });
    }

    fn show_update(&self, win: Option<WinId>) {
        let Some(release) = &self.updates.release else { return };
        let message = json!({
            "type": "update", "version": release.version, "current": env!("CARGO_PKG_VERSION"), "date": release.date,
            "notes": release.notes, "size": release.asset().map_or(0, |a| a.size), "percent": self.updates.percent,
        });
        for w in self.wins.iter().filter(|w| win.is_none_or(|id| id == w.host.id)) {
            w.send(&message);
        }
    }

    /// Hides or shows the pages after a question that covers them appeared or was answered.
    pub(super) fn show_pages_again(&mut self) {
        let tabs: Vec<_> = self.wins.iter().map(|w| (w.host.id, w.active)).collect();
        for (win, tab) in tabs {
            self.select(win, tab);
        }
    }

    fn update_step(&mut self, step: &'static str) {
        self.updates.step = step;
        self.changed = true;
    }

    fn load_update(&mut self) {
        let updates = &mut self.updates;
        let Some(release) = updates.release.clone().filter(|_| !matches!(updates.step, "loading" | "installing" | "ready")) else { return };
        updates.percent = 0;
        let (folder, proxy) = (updates.folder.clone(), self.proxy.clone());
        std::thread::spawn(move || {
            let done = update::load(&folder, &release, |bytes| drop(proxy.send_event(Msg::Update(News::Bytes(bytes)))));
            let _ = proxy.send_event(Msg::Update(News::Loaded(done.map_err(|e| e.to_string()))));
        });
        self.update_step("loading");
    }

    pub(super) fn update_news(&mut self, news: News) {
        match news {
            News::Checked(found, asker) => {
                self.updates.checking = false;
                let fresh = found.as_ref().ok().filter(|r| r.is_new() && r.asset().is_some());
                let result = if found.is_err() { "failed" } else if fresh.is_some() { "found" } else { "none" };
                if let Err(e) = &found {
                    eprintln!("could not look for updates: {e}");
                    // Computers are often not online yet when they start.
                    self.updates.due = Instant::now() + AGAIN / 12;
                }
                if let Some(release) = fresh {
                    let known = self.updates.release.as_ref().is_some_and(|r| r.version == release.version);
                    let was = self.updates.is_blocking();
                    self.updates.release = Some(release.clone());
                    if !known {
                        self.updates.waived = false;
                        self.update_step("found");
                    }
                    if self.updates.is_blocking() {
                        self.load_update();
                        if !was {
                            self.show_pages_again();
                            self.show_update(None);
                        }
                    }
                }
                if let Some(win) = asker.and_then(|id| self.win(id)) {
                    win.send(&json!({"type": "updateChecked", "result": result}));
                    if result == "found" {
                        self.show_update(asker);
                    }
                }
            }
            News::Bytes(bytes) => {
                let all = self.updates.release.as_ref().and_then(Release::asset).map_or(1, |a| a.size);
                let percent = (bytes * 100 / all).min(99);
                if percent != self.updates.percent {
                    self.updates.percent = percent;
                    self.wins.iter().for_each(|w| w.send(&json!({"type": "updateProgress", "percent": percent})));
                }
            }
            News::Loaded(Ok(())) => {
                self.update_step("ready");
                self.asked = true;
                self.show_update(if self.updates.is_blocking() { None } else { Some(self.focused) });
            }
            News::Installed(Ok(next)) => {
                self.updates.next = next;
                self.quit();
            }
            News::Loaded(Err(e)) | News::Installed(Err(e)) => {
                eprintln!("could not update: {e}");
                self.update_step("failed");
            }
        }
    }

    pub(super) fn update_command(&mut self, win: WinId, command: &Value) {
        match command["do"].as_str().unwrap_or_default() {
            "check" => self.look_for_update(Some(win)),
            "show" => self.show_update(Some(win)),
            "place" => {
                if let Some(w) = self.win_mut(win) {
                    w.make_room(&command["place"], true);
                }
            }
            "load" => self.load_update(),
            "page" => platform::open_external(&update::page()),
            // An urgent update can only be put off when it does not work.
            "later" if self.updates.step == "failed" => {
                self.updates.waived = true;
                self.changed = true;
                self.show_pages_again();
            }
            "install" if self.updates.step == "ready" => {
                let Some(release) = self.updates.release.clone() else { return };
                let (folder, proxy) = (self.updates.folder.clone(), self.proxy.clone());
                std::thread::spawn(move || {
                    let done = update::install(&folder, &release).map_err(|e| e.to_string());
                    let _ = proxy.send_event(Msg::Update(News::Installed(done)));
                });
                self.update_step("installing");
            }
            _ => {}
        }
    }
}
