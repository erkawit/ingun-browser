//! Tabs that show a PDF file; see `pdf`.

use super::{App, Tab, json, platform, view};
use crate::{Msg, TabId, WinId, pdf};
use serde_json::Value;
use std::path::PathBuf;

impl Tab {
    pub(super) fn show_pdf(&mut self, path: PathBuf) {
        self.title = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.icon.clear();
        self.pdf = Some(path);
    }

    pub(super) fn leave_pdf(&mut self) {
        if let Some(path) = self.pdf.take() {
            pdf::close(self.id);
            // Files from the web were only kept for looking at them.
            if path.starts_with(pdf::cache()) {
                let _ = std::fs::remove_file(path);
            }
        }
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
        let Some(tab) = self.win(win).and_then(|w| w.tab(w.active)) else { return };
        let (Some(path), id) = (tab.pdf.clone(), tab.id) else { return };
        match command["do"].as_str().unwrap_or_default() {
            "open" => {
                let password = command["password"].as_str().unwrap_or_default();
                pdf::open(id, path, password.into());
                let again = !password.is_empty();
                self.ask_pdf(id, "open", json!({"do": "open", "again": again}));
            }
            "text" => self.ask_pdf(id, "text", command.clone()),
            "find" => self.ask_pdf(id, "find", command.clone()),
            "save" => {
                let target = view::free_path(&view::download_dir(&self.store.settings), &view::safe_name(&path.file_name().unwrap_or_default().to_string_lossy()));
                match std::fs::copy(&path, &target) {
                    Ok(_) => platform::reveal(&target),
                    Err(e) => eprintln!("could not save the PDF: {e}"),
                }
            }
            _ => {}
        }
    }

    pub(super) fn ask_pdf(&self, id: TabId, kind: &'static str, what: Value) {
        let (proxy, page, again) = (self.proxy.clone(), what["page"].clone(), what["again"].clone());
        pdf::ask(id, what, move |answer| {
            let mut answer: Value = serde_json::from_slice(&answer).unwrap_or_else(|_| json!({}));
            answer["page"] = page;
            answer["again"] = again;
            let _ = proxy.send_event(Msg::Pdf(id, kind, answer));
        });
    }

    pub(super) fn pdf_answer(&mut self, id: TabId, kind: &str, answer: &Value) {
        let Some(win) = self.owner(id).and_then(|w| self.win(w)) else { return };
        if kind == "print" {
            let sizes: Vec<[f64; 2]> = serde_json::from_value(answer["pages"].clone()).unwrap_or_default();
            if let (Some(asker), Some(tab)) = (pdf::asker(id), win.tab(id)) {
                platform::print_pdf(&win.host.window, &tab.title, sizes, asker);
            }
        } else if win.active == id {
            win.send(&json!({"type": "pdf", "kind": kind, "answer": answer}));
        }
    }
}
