//! Asking whether the browser may keep passwords and keys, and deleting them when it may not.

use super::{App, json, platform, view};
use crate::{WinId, address, store::Settings};
use serde_json::Value;

impl Settings {
    pub fn may_keep_secrets(&self) -> bool {
        self.consent == "yes"
    }
}

impl App {
    /// The question covers the pages until it is answered. Private windows keep nothing, so they do not ask.
    pub(super) fn asks_consent(&self, private: bool) -> bool {
        self.store.settings.consent.is_empty() && !private
    }

    /// The user has to answer something first, so no page shows.
    pub(super) fn is_covered(&self, private: bool) -> bool {
        self.updates.is_blocking() || self.asks_consent(private)
    }

    /// For the interface: what there is to lose.
    pub(super) fn consent_state(&self, private: bool) -> Value {
        json!({
            "value": self.store.settings.consent,
            "asks": self.asks_consent(private),
            "account": self.account.name(),
            "engine": self.engine_may_hold_passwords(),
            "backup": self.store.settings.backup_file,
        })
    }

    /// The engine of Windows has a password store. It does not say whether there is something in it.
    fn engine_may_hold_passwords(&self) -> bool {
        cfg!(windows) && (self.store.settings.may_keep_secrets() || self.asks_consent(false) && !self.store.history.is_empty())
    }

    pub(super) fn consent_command(&mut self, win: WinId, command: &Value) {
        match command["do"].as_str().unwrap_or_default() {
            "yes" => self.store.settings.consent = "yes".into(),
            "no" => {
                let holds = self.account.exists() || self.engine_may_hold_passwords();
                if holds && command["agreed"] != json!(true) {
                    return;
                }
                if !self.delete_account() {
                    if let Some(w) = self.win(win) {
                        w.send(&json!({"type": "consentFailed"}));
                    }
                    return;
                }
                if holds {
                    // Any normal view reaches the store of the whole profile.
                    if let Some(w) = self.wins.iter().find(|w| !w.host.private) {
                        platform::forget_passwords(&w.ui);
                    }
                }
                self.store.settings.consent = "no".into();
            }
            _ => return,
        }
        self.password_setting_changed();
        self.settings_changed();
        self.store.flush();
        self.refresh("account");
        self.show_pages_again();
    }

    /// What the script against gambling advertisements needs to know, as JSON.
    pub(super) fn blocking(&self) -> String {
        json!({"on": self.store.settings.block, "off": self.store.settings.block_off}).to_string()
    }

    /// Whether advertisements are blocked on the site of an address.
    pub(super) fn blocks_on(&self, url: &str) -> bool {
        let settings = &self.store.settings;
        settings.block && address::host(url).is_none_or(|h| !settings.block_off.iter().any(|s| crate::block::within(&h, s)))
    }

    /// Passes a change of the setting on to the pages that are open.
    pub(super) fn blocking_changed(&self) {
        let blocking = self.blocking();
        for win in &self.wins {
            win.host.blocking.replace(blocking.clone());
            for tab in win.tabs.iter().filter(|t| t.view.is_some()) {
                tab.run(&view::ads(self.blocks_on(&tab.url)));
            }
        }
    }
}
