//! The account page, saving and filling logins, backups and imports.

use super::{App, address, json, platform, view};
use crate::{
    Msg, TabId, WinId, import,
    store::Bookmark,
    vault::{self, Contents, Entry, Error, Key, Sealed},
};
use serde_json::Value;
use std::{
    fmt,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

/// The account closes after this long without being used.
const LOCK_AFTER: Duration = Duration::from_secs(15 * 60);
const CLIPBOARD_TIME: Duration = Duration::from_secs(30);
const SHORTEST_PASSWORD: usize = 10;

pub struct Account {
    path: PathBuf,
    sealed: Option<Sealed>,
    open: Option<(Key, Contents)>,
    used: Instant,
    /// A password is being checked, which takes a moment on purpose.
    busy: bool,
    /// Shown once, right after it was made.
    code: Option<Zeroizing<String>>,
    then: Then,
    offer: Option<Offer>,
    copied: Option<Zeroizing<String>>,
    backup_due: bool,
    backup_error: String,
}

/// What the user wanted when the account turned out to be locked.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Nothing,
    Save,
    Fill(TabId),
}

/// A login the user just typed, until the user decides whether to keep it.
struct Offer {
    tab: TabId,
    entry: Entry,
    tries: u8,
}

pub enum Answer {
    Opened { sealed: Option<Sealed>, key: Key, contents: Box<Contents>, code: Option<Zeroizing<String>>, restored: bool },
    Slot { name: &'static str, from: Sealed, code: Option<Zeroizing<String>> },
    Failed(Error),
}

/// Leaves out the secrets.
impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Answer")
    }
}

impl Account {
    pub fn load(path: PathBuf) -> Self {
        let sealed = path.exists().then(|| Sealed::read(&path)).and_then(|s| s.map_err(|e| eprintln!("could not read the account: {e:?}")).ok());
        Self {
            path,
            sealed,
            open: None,
            used: Instant::now(),
            busy: false,
            code: None,
            then: Then::Nothing,
            offer: None,
            copied: None,
            backup_due: false,
            backup_error: String::new(),
        }
    }

    pub fn exists(&self) -> bool {
        self.sealed.is_some()
    }

    pub fn name(&self) -> Option<&str> {
        self.sealed.as_ref().map(|s| s.name.as_str())
    }

    fn lock(&mut self) {
        self.open = None;
        self.code = None;
    }

    /// Encrypts the contents again and saves them.
    fn save(&mut self) -> Result<(), Error> {
        if let (Some(sealed), Some((key, contents))) = (&mut self.sealed, &self.open) {
            sealed.seal(key, contents)?;
            sealed.write(&self.path).map_err(|e| Error::System(e.to_string()))?;
            self.backup_due = true;
        }
        Ok(())
    }

    /// For the key button in the address bar.
    pub fn state_for(&self, url: &str, has_field: bool) -> Value {
        let Some(origin) = vault::origin(url).filter(|_| self.exists()) else { return json!("") };
        match &self.open {
            Some((_, contents)) if contents.logins(&origin).next().is_some() => json!("ready"),
            _ if has_field => json!(if self.open.is_some() { "none" } else { "locked" }),
            _ => json!(""),
        }
    }
}

fn error_name(error: &Error) -> &'static str {
    match error {
        Error::Wrong => "wrong",
        Error::Format => "format",
        Error::System(text) => {
            eprintln!("account: {text}");
            "system"
        }
    }
}

impl App {
    pub(super) fn account_data(&self) -> Value {
        let a = &self.account;
        let mut data = json!({
            "state": if a.open.is_some() { "open" } else if a.exists() { "locked" } else { "none" },
            "name": a.sealed.as_ref().map(|s| &s.name),
            "busy": a.busy,
            "code": a.code.as_ref().map(|c| c.as_str()),
            "device": platform::has_device_key(),
            "deviceOn": a.sealed.as_ref().is_some_and(|s| s.has_secret(vault::DEVICE)),
            "consent": self.store.settings.may_keep_secrets(),
            "backup": self.store.settings.backup_file,
            "backupError": a.backup_error,
        });
        if let Some((_, contents)) = &a.open {
            // Secrets stay here until the user asks for one.
            data["entries"] = contents
                .entries
                .iter()
                .map(|e| json!({"id": e.id, "kind": e.kind, "site": e.site, "user": e.user, "note": e.note, "changed": e.changed}))
                .collect();
            data["never"] = json!(contents.never);
        }
        data
    }

    fn account_changed(&mut self) {
        self.changed = true;
        self.refresh("account");
    }

    fn account_error(&self, win: WinId, error: &str) {
        if let Some(w) = self.win(win) {
            w.send(&json!({"type": "accountError", "error": error}));
        }
    }

    /// Runs the slow part on another thread, so the browser stays responsive.
    fn stretch(&mut self, win: WinId, work: impl FnOnce() -> Result<Answer, Error> + Send + 'static) {
        if self.account.busy {
            return;
        }
        self.account.busy = true;
        self.account.used = Instant::now();
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            let _ = proxy.send_event(Msg::Account(win, work().unwrap_or_else(Answer::Failed)));
        });
        self.account_changed();
    }

    pub(super) fn account_command(&mut self, win: WinId, command: &Value) {
        let text = |key: &str| Zeroizing::new(command[key].as_str().unwrap_or_default().to_owned());
        self.account.used = Instant::now();
        let id = command["entry"].as_u64().unwrap_or(0);
        match command["do"].as_str().unwrap_or_default() {
            "create" if self.may_start_account() => {
                let (name, password) = (text("name"), text("password"));
                if password.chars().count() < SHORTEST_PASSWORD {
                    return self.account_error(win, "short");
                }
                self.stretch(win, move || {
                    let code = vault::new_code()?;
                    let contents = Contents::default();
                    let (sealed, key) = Sealed::create(name.trim(), &password, &code, &contents)?;
                    Ok(Answer::Opened { sealed: Some(sealed), key, contents: contents.into(), code: Some(code), restored: false })
                });
            }
            "restore" if self.may_start_account() => {
                let (file, secret, slot) = (text("file"), text("secret"), slot(command));
                self.stretch(win, move || {
                    let sealed = Sealed::parse(file.as_bytes())?;
                    let (key, contents) = sealed.open(slot, &secret)?;
                    Ok(Answer::Opened { sealed: Some(sealed), key, contents: contents.into(), code: None, restored: true })
                });
            }
            "unlock" => {
                if let Some(sealed) = self.account.sealed.clone() {
                    let (secret, slot) = (text("secret"), slot(command));
                    self.stretch(win, move || {
                        let secret = if slot == vault::DEVICE { platform::device_key(false).map_err(Error::System)? } else { secret };
                        let (key, contents) = sealed.open(slot, &secret)?;
                        Ok(Answer::Opened { sealed: None, key, contents: contents.into(), code: None, restored: false })
                    });
                }
            }
            "lock" => {
                self.account.lock();
                self.account_changed();
            }
            "codeSaved" => {
                self.account.code = None;
                self.account_changed();
            }
            "password" => {
                let (old, new) = (text("old"), text("password"));
                if new.chars().count() < SHORTEST_PASSWORD {
                    return self.account_error(win, "short");
                }
                // Someone who has just used the recovery code does not know the old password.
                let slot = slot(command);
                self.change_slot(win, vault::PASSWORD, move |sealed| {
                    sealed.open(slot, &old)?;
                    Ok((new, None))
                });
            }
            "newCode" => {
                let password = text("old");
                self.change_slot(win, vault::RECOVERY, move |sealed| {
                    sealed.open(vault::PASSWORD, &password)?;
                    let code = vault::new_code()?;
                    Ok((code.clone(), Some(code)))
                });
            }
            "device" if command["on"].as_bool() == Some(true) => {
                self.change_slot(win, vault::DEVICE, |_| Ok((platform::device_key(true).map_err(Error::System)?, None)));
            }
            "device" => {
                if let (Some(sealed), true) = (&mut self.account.sealed, self.account.open.is_some()) {
                    sealed.remove_secret(vault::DEVICE);
                }
                self.save_account(win);
            }
            "put" => {
                let kind = if command["kind"] == json!("key") { "key" } else { "login" };
                let site = text("site");
                let site = if kind == "key" {
                    Some(site.trim().to_owned()).filter(|s| !s.is_empty())
                } else {
                    vault::origin(&if site.contains("://") { site.to_string() } else { format!("https://{}", site.trim()) })
                };
                let Some(site) = site else { return self.account_error(win, "site") };
                if let Some((_, contents)) = &mut self.account.open {
                    let mut secret = text("secret").to_string();
                    if secret.is_empty()
                        && let Some(old) = contents.entries.iter().find(|e| id != 0 && e.id == id)
                    {
                        secret.clone_from(&old.secret);
                    }
                    if secret.is_empty() {
                        return self.account_error(win, "secret");
                    }
                    contents.put(Entry { id, kind: kind.into(), site, user: text("user").to_string(), secret, note: text("note").to_string(), changed: 0 });
                }
                self.save_account(win);
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "accountDone"}));
                }
            }
            "remove" => {
                if let Some((_, contents)) = &mut self.account.open {
                    contents.entries.retain(|e| e.id != id);
                }
                self.save_account(win);
            }
            "allow" => {
                if let Some((_, contents)) = &mut self.account.open {
                    contents.never.retain(|s| *s != *text("site"));
                }
                self.save_account(win);
            }
            "reveal" | "copy" => {
                let Some(entry) = self.account.open.as_ref().and_then(|(_, c)| c.entries.iter().find(|e| e.id == id)) else { return };
                let secret = Zeroizing::new(entry.secret.clone());
                if command["do"] == json!("copy") {
                    self.copy_secret(secret);
                } else if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "secret", "entry": id, "secret": *secret}));
                }
            }
            "copyCode" => {
                if let Some(code) = self.account.code.clone() {
                    self.copy_secret(code);
                }
            }
            "importPasswords" => {
                let found = vault::read_csv(&text("file"));
                let count = found.len();
                if let Some((_, contents)) = &mut self.account.open {
                    found.into_iter().for_each(|e| contents.put(e));
                }
                self.save_account(win);
                self.tell_import(win, json!({"passwords": count}));
            }
            "backup" => {
                let Some((host, name)) = self.win(win).map(|w| w.host.clone()).zip(self.account.sealed.as_ref().map(|s| s.name.clone())) else { return };
                if let Some(folder) = platform::pick_folder(&host.window, &view::download_dir(&self.store.settings)) {
                    self.backup_to(&folder, &name);
                }
            }
            #[cfg(feature = "testing")]
            "backupTo" => {
                let name = self.account.sealed.as_ref().map(|s| s.name.clone()).unwrap_or_default();
                self.backup_to(std::path::Path::new(text("folder").as_str()), &name);
            }
            "backupShow" => platform::reveal(std::path::Path::new(&self.store.settings.backup_file)),
            "delete" => {
                self.delete_account();
                self.password_setting_changed();
                self.settings_changed();
                self.account_changed();
            }
            _ => {}
        }
    }

    fn may_start_account(&self) -> bool {
        !self.account.exists() && self.store.settings.may_keep_secrets()
    }

    /// The file is useless without the password, but the user asked for it to go. False if it is still there.
    pub(super) fn delete_account(&mut self) -> bool {
        if self.account.path.exists()
            && let Err(e) = std::fs::remove_file(&self.account.path)
        {
            eprintln!("could not delete the account: {e}");
            return false;
        }
        let had_device_key = self.device_unlocks();
        self.account = Account::load(self.account.path.clone());
        self.store.settings.backup_file.clear();
        if had_device_key {
            thread::spawn(platform::forget_device_key);
        }
        true
    }

    fn change_slot(&mut self, win: WinId, name: &'static str, secret: impl FnOnce(&Sealed) -> Result<(Zeroizing<String>, Option<Zeroizing<String>>), Error> + Send + 'static) {
        let (Some(sealed), Some((key, _))) = (&self.account.sealed, &self.account.open) else { return };
        let (mut from, key) = (sealed.clone(), key.clone());
        self.stretch(win, move || {
            let (secret, code) = secret(&from)?;
            from.set_secret(name, &secret, &key)?;
            Ok(Answer::Slot { name, from, code })
        });
    }

    fn save_account(&mut self, win: WinId) {
        if let Err(e) = self.account.save() {
            self.account_error(win, error_name(&e));
        }
        self.account_changed();
    }

    pub(super) fn account_answer(&mut self, win: WinId, answer: Answer) {
        self.account.busy = false;
        self.account.used = Instant::now();
        let then = std::mem::replace(&mut self.account.then, Then::Nothing);
        match answer {
            Answer::Failed(error) => {
                self.account.then = then;
                self.account_changed();
                self.account_error(win, error_name(&error));
            }
            Answer::Slot { name, from, code } => {
                if let Some(sealed) = &mut self.account.sealed {
                    sealed.copy_secret(name, &from);
                }
                self.account.code = code;
                self.save_account(win);
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "accountDone", "slot": name}));
                }
            }
            // The user stopped keeping passwords while the account was being made.
            Answer::Opened { sealed: Some(_), .. } if !self.store.settings.may_keep_secrets() => self.account_changed(),
            Answer::Opened { sealed, key, mut contents, code, restored } => {
                if restored {
                    self.take_from_backup(&mut contents);
                }
                let created = sealed.is_some();
                self.account.code = code;
                self.account.open = Some((key, *contents));
                if created {
                    self.account.sealed = sealed;
                    self.save_account(win);
                    self.password_setting_changed();
                }
                self.account_changed();
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "ask", "kind": ""}));
                }
                match then {
                    Then::Nothing => {}
                    Then::Save => self.keep_offer(win),
                    Then::Fill(tab) => self.fill(win, tab, None),
                }
            }
        }
    }

    /// Moves bookmarks and settings out of a restored backup. Folders of the old computer stay behind.
    fn take_from_backup(&mut self, contents: &mut Contents) {
        self.add_bookmarks(std::mem::take(&mut contents.bookmarks));
        if let Some(mut settings) = contents.settings.take() {
            settings.download_dir = std::mem::take(&mut self.store.settings.download_dir);
            settings.last_dir = std::mem::take(&mut self.store.settings.last_dir);
            settings.backup_file = std::mem::take(&mut self.store.settings.backup_file);
            settings.consent = std::mem::take(&mut self.store.settings.consent);
            settings.downloader = std::mem::take(&mut self.store.settings.downloader);
            self.store.settings = settings;
            for win in &self.wins {
                win.host.window.set_theme(self.theme());
            }
            self.apply_theme();
            self.rebuild_menu_bar();
            platform::prepare_filter(&self.store.settings, &self.proxy);
            self.blocking_changed();
            self.settings_changed();
        }
    }

    fn copy_secret(&mut self, secret: Zeroizing<String>) {
        platform::write_secret(&secret);
        self.account.copied = Some(secret);
        self.later(CLIPBOARD_TIME, Msg::ForgetCopied);
    }

    /// Empties the clipboard if the copied password is still there.
    pub(super) fn forget_copied(&mut self) {
        if let Some(copied) = self.account.copied.take()
            && platform::read_clipboard().is_some_and(|now| Zeroizing::new(now) == copied)
        {
            platform::write_clipboard("");
        }
    }

    pub(super) fn later(&self, time: Duration, msg: Msg) {
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            thread::sleep(time);
            let _ = proxy.send_event(msg);
        });
    }

    // ---- Backups ----

    fn backup_to(&mut self, folder: &std::path::Path, name: &str) {
        // A new name each time, so the backup of another account is never replaced.
        let file = view::free_path(folder, &view::safe_name(&format!("IngUn {name}.ingun")));
        self.store.settings.backup_file = file.to_string_lossy().into_owned();
        self.settings_changed();
        self.account.backup_due = true;
        self.backup();
        self.account_changed();
    }

    /// Keeps the backup file up to date with passwords, bookmarks and settings.
    pub(super) fn backup(&mut self) {
        let file = PathBuf::from(&self.store.settings.backup_file);
        let a = &mut self.account;
        let (Some(sealed), Some((key, contents))) = (&a.sealed, &mut a.open) else { return };
        if !std::mem::take(&mut a.backup_due) || file.as_os_str().is_empty() {
            return;
        }
        contents.bookmarks.clone_from(&self.store.bookmarks);
        contents.settings = Some(self.store.settings.clone());
        let copy = sealed.backup(key, contents);
        contents.bookmarks.clear();
        contents.settings = None;
        let result = copy.and_then(|c| c.write(&file).map_err(|e| Error::System(e.to_string())));
        a.backup_error = result.err().map(|e| format!("{e:?}")).unwrap_or_default();
        if !a.backup_error.is_empty() {
            eprintln!("backup failed: {}", a.backup_error);
            // Try again with the next tick, for example when a USB drive is back.
            a.backup_due = true;
        }
    }

    pub(super) fn account_tick(&mut self) {
        let failed = !self.account.backup_error.is_empty();
        self.backup();
        if self.account.open.is_some() && self.account.used.elapsed() > LOCK_AFTER {
            self.account.lock();
            self.account_changed();
        } else if failed != !self.account.backup_error.is_empty() {
            self.account_changed();
        }
    }

    pub(super) fn backup_soon(&mut self) {
        self.account.backup_due = true;
    }

    // ---- Logins in pages ----

    /// With an account, the engine's own password store is not used.
    pub(super) fn password_setting_changed(&self) {
        for win in &self.wins {
            win.host.save_passwords.set(self.engine_saves_passwords());
            win.host.keep_forms.set(self.store.settings.may_keep_secrets());
            for view in win.tabs.iter().filter_map(|t| t.view.as_ref()) {
                platform::tune_tab(view, &win.host);
            }
        }
    }

    pub(super) fn engine_saves_passwords(&self) -> bool {
        self.store.settings.may_keep_secrets() && !self.account.exists()
    }

    /// A message from the script in a page. Anything in a page can send these, so they can do no
    /// more than show the user a question about that same page.
    pub(super) fn page_message(&mut self, id: TabId, url: &str, body: &str) {
        if body.starts_with(r#"{"k":"media""#) && body.len() <= 16_384 {
            return self.media_message(id, url, body);
        }
        let save = !self.is_private(id) && self.store.settings.may_keep_secrets();
        if !self.account.exists() || body.len() > 4096 {
            return;
        }
        let Ok(message) = serde_json::from_str::<Value>(body) else { return };
        let (Some(origin), Some(tab)) = (vault::origin(url), self.tab_mut(id)) else { return };
        if vault::origin(&tab.url).as_ref() != Some(&origin) && !tab.loading {
            return;
        }
        let text = |key: &str| message[key].as_str().unwrap_or_default().to_owned();
        match message["k"].as_str().unwrap_or_default() {
            "field" => {
                tab.has_login = true;
                self.changed = true;
            }
            "user" => tab.login_user = text("user"),
            "login" if save => {
                let user = Some(text("user")).filter(|u| !u.is_empty()).unwrap_or_else(|| tab.login_user.clone());
                let entry = Entry { kind: "login".into(), site: origin, user, secret: text("secret"), ..Entry::default() };
                if entry.secret.is_empty() || self.account.open.as_ref().is_some_and(|(_, c)| c.never.contains(&entry.site) || c.has(&entry)) {
                    return;
                }
                self.account.offer = Some(Offer { tab: id, entry, tries: 0 });
                self.later(Duration::from_millis(1500), Msg::Offer(id));
            }
            _ => {}
        }
    }

    /// Asks only once the login form is gone, because a form that stays usually means a wrong password.
    pub(super) fn offer(&mut self, id: TabId) {
        let proxy = self.proxy.clone();
        let Some(offer) = self.account.offer.as_mut().filter(|o| o.tab == id) else { return };
        offer.tries += 1;
        let asked = self.tab_mut(id).and_then(|t| t.view.as_ref()).is_some_and(|view| {
            let answer = move |left: String| {
                let _ = proxy.send_event(Msg::OfferAnswer(id, left == "true"));
            };
            view.evaluate_script_with_callback(view::LOGIN_LEFT_SCRIPT, answer).is_ok()
        });
        if !asked {
            self.offer_answer(id, false);
        }
    }

    pub(super) fn offer_answer(&mut self, id: TabId, left: bool) {
        let Some(offer) = self.account.offer.as_ref().filter(|o| o.tab == id) else { return };
        if left {
            if offer.tries < 7 {
                self.later(Duration::from_millis(1500), Msg::Offer(id));
            } else {
                self.account.offer = None;
            }
            return;
        }
        let known = self.account.open.as_ref().is_some_and(|(_, c)| c.logins(&offer.entry.site).any(|e| e.user == offer.entry.user));
        let question = json!({
            "type": "ask", "kind": "save", "site": offer.entry.site, "user": offer.entry.user,
            "locked": self.account.open.is_none(), "known": known, "device": self.device_unlocks(),
        });
        let win = self.owner(id).unwrap_or(self.focused);
        if let Some(w) = self.win(win) {
            w.send(&question);
        }
    }

    fn device_unlocks(&self) -> bool {
        self.account.sealed.as_ref().is_some_and(|s| s.has_secret(vault::DEVICE))
    }

    pub(super) fn offer_command(&mut self, win: WinId, command: &Value) {
        match command["do"].as_str().unwrap_or_default() {
            "save" => {
                if let (Some(offer), Some(user)) = (&mut self.account.offer, command["user"].as_str()) {
                    offer.entry.user = user.into();
                }
                if self.account.open.is_some() {
                    self.keep_offer(win);
                } else {
                    self.account.then = Then::Save;
                    self.account_command(win, &unlock(command));
                }
            }
            "never" => {
                if let (Some(offer), Some((_, contents))) = (self.account.offer.take(), &mut self.account.open) {
                    contents.never.push(offer.entry.site.clone());
                    self.save_account(win);
                }
            }
            "fill" => {
                if let Some(id) = self.win(win).map(|w| w.active) {
                    self.fill(win, id, command["entry"].as_u64());
                }
            }
            "unlock" => self.account_command(win, &unlock(command)),
            _ => {
                self.account.offer = None;
                self.account.then = Then::Nothing;
            }
        }
    }

    fn keep_offer(&mut self, win: WinId) {
        if let (Some(offer), Some((_, contents))) = (self.account.offer.take(), &mut self.account.open) {
            contents.put(offer.entry);
            self.save_account(win);
        }
    }

    /// Fills in a login, only when the user asks for it and only on the site it belongs to.
    pub(super) fn fill(&mut self, win: WinId, id: TabId, chosen: Option<u64>) {
        self.account.used = Instant::now();
        let device = self.device_unlocks();
        let Some(w) = self.win(win) else { return };
        let Some(tab) = w.tab(id) else { return };
        let Some(origin) = vault::origin(&tab.url) else { return };
        let Some((_, contents)) = &self.account.open else {
            w.send(&json!({"type": "ask", "kind": "unlock", "site": origin, "device": device}));
            self.account.then = Then::Fill(id);
            return;
        };
        let logins: Vec<&Entry> = contents.logins(&origin).filter(|e| chosen.is_none_or(|c| c == e.id)).collect();
        match logins[..] {
            [login] => {
                let script = Zeroizing::new(format!("({})({},{},{})", view::FILL_SCRIPT, json!(origin), json!(login.user), json!(login.secret)));
                tab.run(&script);
                if let Some(view) = &tab.view {
                    let _ = view.focus();
                }
                w.send(&json!({"type": "ask", "kind": ""}));
            }
            _ => {
                let list: Vec<Value> = logins.iter().map(|e| json!({"id": e.id, "user": e.user})).collect();
                w.send(&json!({"type": "ask", "kind": "logins", "site": origin, "logins": list}));
            }
        }
    }

    // ---- Import from other browsers ----

    pub(super) fn import_command(&mut self, win: WinId, command: &Value) {
        let sources = import::sources();
        match command["from"].as_u64() {
            None => {
                if let Some(w) = self.win(win) {
                    w.send(&json!({"type": "sources", "sources": sources}));
                }
            }
            Some(index) => {
                let Some(source) = sources.get(index as usize) else { return };
                let found = import::read(source);
                let (bookmarks, history) = (found.bookmarks.len(), found.history.len());
                self.add_bookmarks(found.bookmarks);
                self.store.add_history(found.history);
                self.refresh("home");
                self.tell_import(win, json!({"bookmarks": bookmarks, "history": history}));
            }
        }
    }

    fn tell_import(&self, win: WinId, counts: Value) {
        if let Some(w) = self.win(win) {
            w.send(&json!({"type": "imported", "counts": counts}));
        }
    }

    pub(super) fn add_bookmarks(&mut self, found: Vec<Bookmark>) {
        let mut known: std::collections::HashSet<String> = self.store.bookmarks.iter().map(|b| b.url.clone()).collect();
        self.store.bookmarks.extend(found.into_iter().filter(|b| address::is_web(&b.url) && known.insert(b.url.clone())));
        self.bookmarks_changed();
    }
}

fn slot(command: &Value) -> &'static str {
    match command["with"].as_str() {
        Some("code") => vault::RECOVERY,
        Some("device") => vault::DEVICE,
        _ => vault::PASSWORD,
    }
}

fn unlock(command: &Value) -> Value {
    let mut unlock = command.clone();
    unlock["do"] = json!("unlock");
    unlock
}
