//! Pictures of pages; see `capture`.

use super::{App, now, platform, view};
use crate::{Msg, TabId, WinId, capture, store::{Download, File}};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

impl App {
    pub(super) fn capture(&mut self, win: WinId, full: bool, pdf: bool) {
        let Some(w) = self.win(win) else { return };
        let Some((tab, page)) = w.tab(w.active).and_then(|t| Some((t, t.view.as_ref()?))) else { return };
        let name: String = if tab.title.is_empty() { "IngUn".into() } else { tab.title.chars().take(80).collect() };
        let name = view::safe_name(&format!("{name}.{}", if pdf { "pdf" } else { "png" }));
        let path = view::free_path(&w.host.download_dir.borrow(), &name);
        w.send(&json!({"type": "ask", "kind": "capture"}));
        let (proxy, tab) = (self.proxy.clone(), tab.id);
        if full {
            let _ = page.evaluate_script_with_callback(capture::SCROLL_SCRIPT, move |wait| {
                let (proxy, path) = (proxy.clone(), path.clone());
                let wait = Duration::from_millis(wait.parse::<f64>().unwrap_or(0.0).clamp(0.0, 10_000.0) as u64);
                std::thread::spawn(move || {
                    std::thread::sleep(wait);
                    let _ = proxy.send_event(Msg::Capture { tab, full, path });
                });
            });
        } else {
            let _ = proxy.send_event(Msg::Capture { tab, full, path });
        }
    }

    pub(super) fn capture_now(&mut self, tab: TabId, full: bool, path: PathBuf) {
        let Some(win) = self.owner(tab) else { return };
        let private = self.is_private(tab);
        let Some((page, view)) = self.win(win).and_then(|w| w.tab(tab)).and_then(|t| Some((t, t.view.as_ref()?))) else { return };
        let (id, url) = (view::new_download_id(), page.url.clone());
        platform::capture(view, full, capture::start(path.clone(), self.proxy.clone(), move |error| Msg::Captured { win, id, error }));
        self.store.add_download(Download { id, url, path, state: "active".into(), time: now(), private, page: String::new(), verdict: String::new() });
        self.refresh("downloads");
    }

    pub(super) fn captured(&mut self, win: WinId, id: u64, error: Option<String>) {
        if let Some(e) = &error {
            eprintln!("capture failed: {e}");
        }
        let Some(download) = self.store.downloads.iter_mut().find(|d| d.id == id) else { return };
        download.state = if error.is_none() { "done" } else { "failed" }.into();
        let name = download.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.store.touch(File::Downloads);
        self.refresh("downloads");
        if let Some(w) = self.win(win) {
            w.send(&json!({"type": "ask", "kind": "saved", "ok": error.is_none(), "name": name, "id": id}));
        }
    }
}
