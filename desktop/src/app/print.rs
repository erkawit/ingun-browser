//! The app's own page for printing. A web page is first made into a PDF, and PDF files are used as
//! they are, so what the user sees is what the printer gets. Nothing of this stays after printing.
//!
//! macOS keeps the dialog of the system, which has a preview of its own.

use super::{App, Tab, document::Leaf, json, platform, view};
use crate::{Msg, TabId, WinId, pdf};
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;

/// What the user chose for a web page.
#[derive(Clone, Deserialize)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Layout {
    pub landscape: bool,
    /// Millimetres, upright.
    pub paper: [f64; 2],
    pub margin: f64,
    pub scale: f64,
    pub background: bool,
    pub header: bool,
}

/// What the user chose for the printer.
#[derive(Clone, Deserialize)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Order {
    pub printer: String,
    pub copies: u32,
    pub color: bool,
    /// 1 for one side, 2 for turning over the long edge and 3 for the short edge, as in Windows.
    pub duplex: i16,
    /// The printer's number for the paper size, or 0 for its usual one.
    pub paper: i16,
    /// upright, wide or auto
    pub turn: String,
    /// Make pages smaller that do not fit into the area the printer reaches.
    pub fit: bool,
    /// Places in the shown document.
    pub pages: Vec<usize>,
}

/// A web page made into a PDF.
#[derive(Default)]
pub(super) struct Sheets {
    /// The PDF's id and file.
    file: Option<(TabId, PathBuf)>,
    leaves: Vec<Leaf>,
    /// The engine makes one PDF at a time; this is the layout to use next.
    busy: bool,
    next: Option<Layout>,
    /// The page asked to be closed, which has to wait.
    pub(super) close: bool,
    /// The PDF is a file from inside the page, which is printed as it is.
    as_is: bool,
}

impl Sheets {
    fn drop_file(&mut self) {
        self.leaves.clear();
        if let Some((id, path)) = self.file.take() {
            pdf::close(id);
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Tab {
    pub(super) fn leave_print(&mut self) {
        if let Some(mut print) = self.print.take() {
            print.drop_file();
        }
    }

    /// Whether the print page shows a PDF file and not a page made into one.
    pub(super) fn prints_file(&self) -> bool {
        self.pdf.is_some() || self.print.as_ref().is_some_and(|p| p.as_is)
    }

    /// The document on the print page.
    fn sheets(&self) -> Vec<Leaf> {
        match (&self.pdf, &self.print) {
            (Some(shown), _) => shown.leaves(),
            (None, Some(print)) => print.leaves.clone(),
            _ => Vec::new(),
        }
    }
}

impl App {
    /// Opens the print page for a tab, or the dialog of the system where there is no print page.
    pub(super) fn print(&mut self, win: WinId, id: TabId) {
        let Some(tab) = self.win_mut(win).and_then(|w| w.tab_mut(id)) else { return };
        if tab.print.is_some() || (tab.view.is_none() && tab.pdf.is_none()) {
            return;
        }
        if !platform::OWN_PRINT || (tab.view.is_some() && !cfg!(windows)) {
            if let Some(view) = &tab.view {
                let _ = view.print();
            } else {
                self.print_with_dialog(win, id);
            }
            return;
        }
        tab.print = Some(Sheets::default());
        if let Some(view) = &tab.view {
            let _ = view.set_visible(false);
        }
        self.changed = true;
        if let Some(w) = self.win(win) {
            let _ = w.ui.focus();
        }
    }

    /// Prints a PDF file with the dialog of the system.
    fn print_with_dialog(&self, win: WinId, id: TabId) {
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(id) else { return };
        let pages: Vec<_> = tab.sheets().iter().filter_map(|(doc, page, size)| Some((pdf::asker(*doc)?, *page, *size))).collect();
        platform::print_dialog(&w.host.window, &tab.title, pages);
    }

    /// The window of a tab, if the user sees the tab and it is not printing yet.
    #[cfg(windows)]
    pub(super) fn in_front(&self, id: TabId) -> Option<WinId> {
        let win = self.owner(id)?;
        self.win(win)?.tab(id).filter(|t| t.print.is_none() && t.view.is_some())?;
        (self.win(win)?.active == id).then_some(win)
    }

    #[cfg(windows)]
    fn engine_view(&mut self, id: TabId) -> Option<platform::Page> {
        self.tab_mut(id)?.view.as_ref().map(wry::WebViewExtWindows::webview)
    }

    /// The print button of the engine's PDF viewer. It shows the PDF files that are part of a page, and those
    /// that a page made itself or got for a form.
    #[cfg(windows)]
    pub(super) fn print_viewer(&mut self, id: TabId, session: String, frame: String) {
        let Some(win) = self.in_front(id) else { return };
        let Some(webview) = self.engine_view(id) else { return };
        let (proxy, viewer) = (self.proxy.clone(), webview.clone());
        platform::print_viewer(&webview, frame, move |shown| match shown {
            platform::Shown::Tab => drop(proxy.send_event(Msg::Again(win, json!({"c": "print", "id": id})))),
            platform::Shown::File(path) => drop(proxy.send_event(Msg::PrintFile(id, path))),
            platform::Shown::Unknown => platform::print_in_viewer(&viewer, &session),
        });
    }

    #[cfg(windows)]
    pub(super) fn print_frame(&mut self, id: TabId, url: String) {
        if self.in_front(id).is_some()
            && let Some(webview) = self.engine_view(id)
        {
            let proxy = self.proxy.clone();
            platform::print_frame(&webview, url, move |path| drop(proxy.send_event(Msg::PrintFile(id, path))));
        }
    }

    /// Opens the print page for a PDF file inside a page.
    #[cfg(windows)]
    pub(super) fn print_file(&mut self, id: TabId, path: PathBuf) {
        let Some(win) = self.in_front(id) else { return drop(std::fs::remove_file(path)) };
        self.print(win, id);
        let doc = view::new_tab_id();
        if let Some(print) = self.tab_mut(id).and_then(|t| t.print.as_mut()) {
            print.as_is = true;
            print.file = Some((doc, path.clone()));
            pdf::open(doc, path, String::new());
            self.ask_pdf(id, doc, "print", json!({"do": "open"}));
        }
    }

    /// Commands that are about the page itself close the print page in front of it.
    pub(super) fn uncover(&mut self, win: WinId, command: &Value) {
        let Some(w) = self.win(win) else { return };
        let id = command["id"].as_u64().map_or(w.active, |i| i as TabId);
        let about_page = matches!(command["c"].as_str(), Some("go" | "home" | "back" | "fwd" | "reload" | "hardReload" | "find" | "capture"));
        if about_page && w.tab(id).is_some_and(|t| t.print.is_some()) {
            self.end_print(win, id);
        }
    }

    pub(super) fn end_print(&mut self, win: WinId, id: TabId) {
        let Some(tab) = self.tab_mut(id) else { return };
        let close = tab.print.as_ref().is_some_and(|p| p.close);
        tab.leave_print();
        self.changed = true;
        if close {
            self.close_tab(win, id);
        } else {
            self.show_again(win, id);
        }
    }

    pub(super) fn print_command(&mut self, win: WinId, command: &Value) {
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(w.active).filter(|t| t.print.is_some()) else { return };
        let id = tab.id;
        let text = |key: &str| command[key].as_str().unwrap_or_default().to_owned();
        match text("do").as_str() {
            "close" => self.end_print(win, id),
            "printers" => {
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let _ = proxy.send_event(Msg::Print(win, "printers", json!(platform::printers())));
                });
            }
            "printer" => {
                let (proxy, name) = (self.proxy.clone(), text("name"));
                std::thread::spawn(move || {
                    let mut facts = platform::printer(&name);
                    facts["name"] = json!(name);
                    let _ = proxy.send_event(Msg::Print(win, "printer", facts));
                });
            }
            "layout" if tab.prints_file() => {
                // Without them the PDF process is still reading, and its answer brings them.
                if !tab.sheets().is_empty() {
                    self.send_sheets(win, id);
                }
            }
            "layout" => {
                if let Ok(layout) = serde_json::from_value(command["layout"].clone()) {
                    self.make_sheets(id, layout);
                }
            }
            "start" => {
                let Ok(order) = serde_json::from_value::<Order>(command["order"].clone()) else { return };
                let sheets = tab.sheets();
                let chosen: Vec<_> = order.pages.iter().filter_map(|i| sheets.get(*i)).filter_map(|(doc, page, size)| Some((pdf::asker(*doc)?, *page, *size))).collect();
                if chosen.is_empty() {
                    return;
                }
                let (name, proxy) = (tab.title.clone(), self.proxy.clone());
                std::thread::spawn(move || {
                    let error = platform::print(&name, &order, &chosen).err();
                    if let Some(e) = &error {
                        eprintln!("could not print: {e}");
                    }
                    let _ = proxy.send_event(Msg::Print(win, "printed", json!({"tab": id, "ok": error.is_none(), "printer": order.printer})));
                });
            }
            "save" => {
                let places: Vec<usize> = serde_json::from_value(command["pages"].clone()).unwrap_or_default();
                self.save_sheets(win, id, &places, command);
            }
            "system" => {
                if tab.prints_file() {
                    self.print_with_dialog(win, id);
                    self.end_print(win, id);
                } else {
                    self.end_print(win, id);
                    if let Some(view) = self.tab_mut(id).and_then(|t| t.view.as_ref()) {
                        let _ = view.print();
                    }
                }
            }
            _ => {}
        }
    }

    /// Has the engine make a PDF of the page, or remembers to do so when it is done with the last one.
    fn make_sheets(&mut self, id: TabId, layout: Layout) {
        let proxy = self.proxy.clone();
        let Some(tab) = self.tab_mut(id) else { return };
        let (Some(print), Some(view)) = (&mut tab.print, &tab.view) else { return };
        if print.busy {
            print.next = Some(layout);
            return;
        }
        print.busy = true;
        let _ = std::fs::create_dir_all(pdf::cache());
        let path = view::free_path(&pdf::cache(), &format!("print-{id}.pdf"));
        let done = path.clone();
        platform::make_pdf(view, &layout, &path, move |ok| drop(proxy.send_event(Msg::Sheets(id, done.clone(), ok))));
    }

    pub(super) fn sheets_made(&mut self, id: TabId, path: PathBuf, ok: bool) {
        let Some(print) = self.tab_mut(id).and_then(|t| t.print.as_mut()) else {
            return drop(std::fs::remove_file(path));
        };
        print.busy = false;
        if let Some(next) = print.next.take() {
            let _ = std::fs::remove_file(path);
            return self.make_sheets(id, next);
        }
        print.drop_file();
        if !ok {
            let _ = std::fs::remove_file(path);
            return self.print_ready(id, &json!({}));
        }
        let doc = view::new_tab_id();
        print.file = Some((doc, path.clone()));
        pdf::open(doc, path, String::new());
        self.ask_pdf(id, doc, "print", json!({"do": "open"}));
    }

    /// The PDF process has read the pages of a web page.
    pub(super) fn print_ready(&mut self, id: TabId, answer: &Value) {
        let Some(win) = self.owner(id) else { return };
        let Some(print) = self.tab_mut(id).and_then(|t| t.print.as_mut()) else { return };
        let sizes: Vec<[f64; 2]> = serde_json::from_value(answer["pages"].clone()).unwrap_or_default();
        if let Some((doc, _)) = print.file.as_ref().filter(|(d, _)| answer["doc"] == json!(d)) {
            print.leaves = sizes.into_iter().enumerate().map(|(i, size)| (*doc, i as u32, size)).collect();
        }
        self.send_sheets(win, id);
    }

    fn send_sheets(&self, win: WinId, id: TabId) {
        if let Some(w) = self.win(win).filter(|w| w.active == id)
            && let Some(tab) = w.tab(id)
        {
            w.send(&json!({"type": "print", "kind": "sheets", "answer": {"pages": tab.sheets(), "web": !tab.prints_file()}}));
        }
    }

    pub(super) fn print_answer(&mut self, win: WinId, kind: &str, answer: &Value) {
        if kind == "printed" {
            let id = answer["tab"].as_u64().unwrap_or(0) as TabId;
            if answer["ok"] == json!(true) && self.tab_mut(id).is_some_and(|t| t.print.is_some()) {
                self.end_print(win, id);
            }
        }
        if let Some(w) = self.win(win) {
            w.send(&json!({"type": "print", "kind": kind, "answer": answer}));
        }
    }

    /// Saves the chosen pages as a PDF instead of printing them.
    fn save_sheets(&mut self, win: WinId, id: TabId, places: &[usize], command: &Value) {
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(id) else { return };
        let (files, pages) = match (&tab.pdf, &tab.print) {
            (Some(shown), _) => shown.parts(Some(places)),
            (None, Some(print)) => {
                let Some((_, path)) = &print.file else { return };
                (vec![(path.clone(), String::new())], places.iter().filter(|p| **p < print.leaves.len()).map(|p| (0, *p as u32)).collect())
            }
            _ => return,
        };
        let title = tab.title.strip_suffix(".pdf").unwrap_or(&tab.title);
        let name = view::safe_name(&format!("{}.pdf", title.chars().take(80).collect::<String>()));
        let folder = view::download_dir(&self.store.settings);
        #[cfg(feature = "testing")]
        let target = Some(command["path"].as_str().map_or_else(|| view::free_path(&folder, &name), PathBuf::from));
        #[cfg(not(feature = "testing"))]
        let target = {
            let _ = command;
            platform::pick_target(&w.host.window, &folder, &name)
        };
        let Some(target) = target.filter(|t| !files.iter().any(|(f, _)| f == t)) else { return };
        self.write_pdf(id, files, pages, target, false, Value::Null);
    }
}
