//! Tabs that show a PDF file; see `pdf`. Changes to the pages are only a list here until the user
//! saves them, so an edited file costs no more memory than one that is only read.

use super::{App, Tab, json, now, platform, view};
use crate::{Msg, TabId, WinId, pdf, store::Download};
use serde_json::Value;
use std::{collections::HashSet, path::PathBuf};

/// The files a tab shows pages of. The first is the one it was opened with.
pub(super) struct Shown {
    /// Differs each time a file is shown, so that the interface also starts over when it is the same one again.
    turn: TabId,
    files: Vec<File>,
    /// Files that wait for their password.
    locked: Vec<File>,
    /// Each page by its file's id and its place in that file.
    pages: Vec<(TabId, u32)>,
}

struct File {
    id: TabId,
    path: PathBuf,
    password: String,
    sizes: Vec<[f64; 2]>,
}

/// A page of a file with its size in points.
pub(super) type Leaf = (TabId, u32, [f64; 2]);

impl Shown {
    pub(super) fn turn(&self) -> TabId {
        self.turn
    }

    fn untouched(&self) -> Vec<(TabId, u32)> {
        self.files.first().map(|f| (0..f.sizes.len() as u32).map(|p| (f.id, p)).collect()).unwrap_or_default()
    }

    pub(super) fn edited(&self) -> bool {
        self.pages != self.untouched()
    }

    pub(super) fn leaves(&self) -> Vec<Leaf> {
        let size = |id: TabId, page: u32| self.files.iter().find(|f| f.id == id)?.sizes.get(page as usize).copied();
        self.pages.iter().filter_map(|(id, page)| Some((*id, *page, size(*id, *page)?))).collect()
    }

    /// What `pdf::export` needs for the pages at the given places, or for all.
    pub(super) fn parts(&self, places: Option<&[usize]>) -> (Vec<pdf::Locked>, Vec<(usize, u32)>) {
        let files = self.files.iter().map(|f| (f.path.clone(), f.password.clone())).collect();
        let part = |(id, page): &(TabId, u32)| Some((self.files.iter().position(|f| f.id == *id)?, *page));
        let pages = match places {
            Some(places) => places.iter().filter_map(|i| part(self.pages.get(*i)?)).collect(),
            None => self.pages.iter().filter_map(part).collect(),
        };
        (files, pages)
    }

    fn state(&self) -> Value {
        json!({"pages": self.leaves(), "edited": self.edited()})
    }
}

impl Tab {
    pub(super) fn show_pdf(&mut self, path: PathBuf) {
        self.title = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.icon.clear();
        let file = File { id: self.id, path, password: String::new(), sizes: Vec::new() };
        self.pdf = Some(Shown { turn: view::new_tab_id(), files: vec![file], locked: Vec::new(), pages: Vec::new() });
    }

    pub(super) fn leave_pdf(&mut self) {
        self.leave_print();
        for file in self.pdf.take().into_iter().flat_map(|p| p.files.into_iter().chain(p.locked)) {
            pdf::close(file.id);
            // Files from the web were only kept for looking at them.
            if file.path.starts_with(pdf::cache()) {
                let _ = std::fs::remove_file(file.path);
            }
        }
    }

    pub(super) fn edited(&self) -> bool {
        self.pdf.as_ref().is_some_and(Shown::edited)
    }
}

impl App {
    /// A PDF from the web has arrived. It takes the place of the page that led to it.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(super) fn pdf_arrived(&mut self, id: TabId, url: &str, path: PathBuf) {
        let Some(win) = self.owner(id) else { return };
        let Some(tab) = self.tab_mut(id) else { return };
        if tab.started == url || tab.title.is_empty() {
            let current = std::mem::replace(&mut tab.url, url.into());
            tab.drop_view();
            if current != url && current != "about:blank" {
                tab.earlier.push(current);
            }
            tab.leave_pdf();
            tab.show_pdf(path);
            self.show_again(win, id);
        } else if let Some(new) = self.add_tab(win, url, Some(id), false) {
            // The file was part of a page, which stays as it is.
            if let Some(tab) = self.tab_mut(new) {
                tab.show_pdf(path);
            }
            self.select(win, new);
        }
        self.changed = true;
    }

    pub(super) fn pdf_command(&mut self, win: WinId, command: &Value) {
        let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(w.active)) else { return };
        let id = tab.id;
        let Some(shown) = &mut tab.pdf else { return };
        let text = |key: &str| command[key].as_str().unwrap_or_default();
        let at = command["at"].as_u64().unwrap_or(0) as usize;
        match text("do") {
            "open" => {
                let file = &mut shown.files[0];
                let password = text("password");
                if !password.is_empty() {
                    file.password = password.into();
                }
                pdf::open(id, file.path.clone(), file.password.clone());
                let again = !password.is_empty();
                self.ask_pdf(id, id, "open", json!({"do": "open", "again": again}));
            }
            "text" => {
                let doc = command["doc"].as_u64().unwrap_or(0) as TabId;
                if shown.files.iter().any(|f| f.id == doc) {
                    self.ask_pdf(id, doc, "text", command.clone());
                }
            }
            "find" => {
                let docs: HashSet<TabId> = shown.pages.iter().map(|p| p.0).collect();
                for doc in docs {
                    self.ask_pdf(id, doc, "find", command.clone());
                }
            }
            "pages" => {
                let pages: Vec<(TabId, u32)> = serde_json::from_value(command["pages"].clone()).unwrap_or_default();
                let known = |(id, page): &(TabId, u32)| shown.files.iter().any(|f| f.id == *id && (*page as usize) < f.sizes.len());
                let mut seen = HashSet::new();
                if !pages.is_empty() && pages.iter().all(|p| known(p) && seen.insert(*p)) {
                    shown.pages = pages;
                }
                self.pages_changed(id, None);
            }
            "unlock" => {
                let doc = command["doc"].as_u64().unwrap_or(0) as TabId;
                if let Some(file) = shown.locked.iter_mut().find(|f| f.id == doc) {
                    file.password = text("password").into();
                    pdf::open(doc, file.path.clone(), file.password.clone());
                    self.ask_pdf(id, doc, "added", json!({"do": "open", "at": at, "again": true}));
                }
            }
            "skip" => {
                let doc = command["doc"].as_u64().unwrap_or(0) as TabId;
                if let Some(i) = shown.locked.iter().position(|f| f.id == doc) {
                    pdf::close(doc);
                    let _ = std::fs::remove_file(shown.locked.remove(i).path);
                }
                self.pages_changed(id, None);
            }
            "discard" => {
                shown.pages = shown.untouched();
                let then = command["then"].clone();
                self.changed = true;
                let _ = self.proxy.send_event(Msg::Again(win, then));
            }
            "export" => {
                let places: Option<Vec<usize>> = serde_json::from_value(command["pages"].clone()).ok();
                self.export_pdf(win, id, places.as_deref(), command);
            }
            "save" => {
                let path = shown.files[0].path.clone();
                let target = view::free_path(&view::download_dir(&self.store.settings), &view::safe_name(&path.file_name().unwrap_or_default().to_string_lossy()));
                match std::fs::copy(&path, &target) {
                    Ok(_) => platform::reveal(&target),
                    Err(e) => eprintln!("could not save the PDF: {e}"),
                }
            }
            _ => {}
        }
    }

    /// Asks where to put a new file with the chosen pages, or all, and writes it on another thread.
    fn export_pdf(&mut self, win: WinId, id: TabId, places: Option<&[usize]>, command: &Value) {
        let Some(w) = self.win(win) else { return };
        let Some((tab, shown)) = w.tab(id).and_then(|t| Some((t, t.pdf.as_ref()?))) else { return };
        let (files, pages) = shown.parts(places);
        let source = &files[0].0;
        let cached = source.starts_with(pdf::cache());
        let folder = if cached { None } else { source.parent().map(PathBuf::from) };
        let folder = folder.unwrap_or_else(|| view::download_dir(&self.store.settings));
        let stem = tab.title.strip_suffix(".pdf").or(tab.title.strip_suffix(".PDF")).unwrap_or(&tab.title);
        let suffix = match (places, self.thai()) {
            (Some(_), true) => "เฉพาะบางหน้า",
            (Some(_), false) => "pages",
            (None, true) => "แก้ไข",
            (None, false) => "edited",
        };
        let name = view::safe_name(&format!("{stem} ({suffix}).pdf"));
        #[cfg(feature = "testing")]
        let target = Some(command["path"].as_str().map_or_else(|| view::free_path(&folder, &name), PathBuf::from));
        #[cfg(not(feature = "testing"))]
        let target = platform::pick_target(&w.host.window, &folder, &name);
        // The pages are read again from their files while they are shown, so those files have to stay as they are
        // unless the tab moves on to the new file.
        let taken = |t: &PathBuf| places.is_some() && files.iter().any(|(f, _)| f == t);
        let Some(target) = target.filter(|t| !taken(t)) else { return };
        self.write_pdf(id, files, pages, target, places.is_none(), command["then"].clone());
    }

    /// `whole` says that the tab is to go on with the new file, or with the command in `then`.
    pub(super) fn write_pdf(&self, id: TabId, files: Vec<pdf::Locked>, pages: Vec<(usize, u32)>, path: PathBuf, whole: bool, then: Value) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let error = pdf::export(&files, &pages, &path).err().map(|e| e.to_string());
            let _ = proxy.send_event(Msg::PdfSaved { tab: id, path, whole, then, error });
        });
    }

    pub(super) fn pdf_saved(&mut self, id: TabId, path: PathBuf, whole: bool, then: Value, error: Option<String>) {
        let Some(win) = self.owner(id) else { return };
        let ok = error.is_none();
        if let Some(e) = error {
            eprintln!("could not write the PDF: {e}");
        }
        let url = url::Url::from_file_path(&path).map(String::from).unwrap_or_default();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let download = view::new_download_id();
        if ok {
            let private = self.is_private(id);
            self.store.add_download(Download { id: download, url: url.clone(), path, state: "done".into(), time: now(), private, page: String::new(), verdict: String::new() });
            self.refresh("downloads");
            if self.tab_mut(id).is_some_and(|t| t.print.is_some()) {
                self.end_print(win, id);
            }
            if whole {
                if let Some(shown) = self.tab_mut(id).and_then(|t| t.pdf.as_mut()) {
                    shown.pages = shown.untouched();
                }
                if then.is_object() {
                    let _ = self.proxy.send_event(Msg::Again(win, then));
                } else {
                    // The tab goes on with the new file.
                    self.go(win, id, &url);
                }
            }
        }
        if let Some(w) = self.win(win) {
            w.send(&json!({"type": "ask", "kind": "saved", "what": "pdf", "ok": ok, "name": name, "id": download}));
        }
    }

    /// The user dropped or chose a file to put between the pages.
    pub(super) fn pdf_dropped(&mut self, id: TabId, path: Option<PathBuf>, at: usize) {
        let doc = view::new_tab_id();
        let Some(shown) = self.tab_mut(id).and_then(|t| t.pdf.as_mut()) else {
            return drop(path.map(std::fs::remove_file));
        };
        let Some(path) = path else { return self.pages_changed(id, Some("broken")) };
        shown.locked.push(File { id: doc, path: path.clone(), password: String::new(), sizes: Vec::new() });
        pdf::open(doc, path, String::new());
        self.ask_pdf(id, doc, "added", json!({"do": "open", "at": at}));
    }

    fn pages_changed(&mut self, id: TabId, problem: Option<&str>) {
        let Some(win) = self.owner(id).and_then(|w| self.win(w)).filter(|w| w.active == id) else { return };
        if let Some(shown) = win.tab(id).and_then(|t| t.pdf.as_ref()) {
            let mut state = shown.state();
            state["problem"] = json!(problem);
            win.send(&json!({"type": "pdf", "kind": "pages", "answer": state}));
        }
        self.changed = true;
    }

    pub(super) fn ask_pdf(&self, id: TabId, doc: TabId, kind: &'static str, what: Value) {
        let (proxy, page, again, at) = (self.proxy.clone(), what["page"].clone(), what["again"].clone(), what["at"].clone());
        pdf::ask(doc, what, move |answer| {
            let mut answer: Value = serde_json::from_slice(&answer).unwrap_or_else(|_| json!({}));
            for (key, value) in [("doc", json!(doc)), ("page", page), ("again", again), ("at", at)] {
                answer[key] = value;
            }
            let _ = proxy.send_event(Msg::Pdf(id, kind, answer));
        });
    }

    pub(super) fn pdf_answer(&mut self, id: TabId, kind: &'static str, mut answer: Value) {
        if kind == "print" {
            return self.print_ready(id, &answer);
        }
        let Some(tab) = self.tab_mut(id) else { return };
        let Some(shown) = &mut tab.pdf else { return };
        let doc = answer["doc"].as_u64().unwrap_or(0) as TabId;
        let sizes: Vec<[f64; 2]> = serde_json::from_value(answer["pages"].clone()).unwrap_or_default();
        if kind == "added" {
            let Some(i) = shown.locked.iter().position(|f| f.id == doc) else { return };
            if answer["error"] == json!("password") {
                answer["name"] = json!(shown.locked[i].path.file_name().map(|n| n.to_string_lossy()));
                return self.tell_pdf(id, "locked", &answer);
            }
            let mut file = shown.locked.remove(i);
            if sizes.is_empty() {
                pdf::close(doc);
                let _ = std::fs::remove_file(file.path);
                return self.pages_changed(id, Some("broken"));
            }
            let at = (answer["at"].as_u64().unwrap_or(0) as usize).min(shown.pages.len());
            shown.pages.splice(at..at, (0..sizes.len() as u32).map(|p| (doc, p)));
            file.sizes = sizes;
            shown.files.push(file);
            return self.pages_changed(id, None);
        }
        if kind == "open" && !sizes.is_empty() {
            shown.files[0].sizes = sizes;
            if shown.pages.is_empty() {
                shown.pages = shown.untouched();
            }
            answer = shown.state();
        }
        self.tell_pdf(id, kind, &answer);
    }

    fn tell_pdf(&self, id: TabId, kind: &str, answer: &Value) {
        if let Some(win) = self.owner(id).and_then(|w| self.win(w)).filter(|w| w.active == id) {
            win.send(&json!({"type": "pdf", "kind": kind, "answer": answer}));
        }
    }

    /// Whether a command would lose changes to a PDF. If so, the user is asked first.
    pub(super) fn keeps_edits(&mut self, win: WinId, command: &Value) -> bool {
        let Some(w) = self.win(win) else { return false };
        let id = command["id"].as_u64().map_or(w.active, |i| i as TabId);
        let edited = |w: &super::Win, which: &dyn Fn(&Tab) -> bool| w.tabs.iter().find(|t| t.edited() && which(t)).map(|t| (w.host.id, t.id));
        let lost = match command["c"].as_str().unwrap_or_default() {
            "close" | "go" | "home" | "back" | "reload" | "hardReload" => edited(w, &|t| t.id == id),
            "closeOthers" => edited(w, &|t| t.id != id && !t.pinned),
            "closeWindow" => edited(w, &|_| true),
            "quit" => self.wins.iter().find_map(|w| edited(w, &|_| true)),
            _ => None,
        };
        let Some((owner, tab)) = lost else { return false };
        if self.win(owner).is_some_and(|w| w.active != tab) {
            self.select(owner, tab);
        }
        let mut then = command.clone();
        then["id"] = json!(id);
        if let Some(w) = self.win(owner) {
            w.host.window.set_minimized(false);
            w.host.window.set_focus();
            let _ = w.ui.focus();
            let name = w.tab(tab).map(|t| t.title.clone());
            w.send(&json!({"type": "unsaved", "name": name, "then": then}));
        }
        true
    }
}
